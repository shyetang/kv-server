//! TCP 服务器实现
//!
//! 提供基于 TCP 的 KV 服务器功能

use std::{sync::Arc, time::Duration};

use crate::network::frame::{decode_request, encode_response, read_frame, write_frame};
use crate::{KvError, Storage};
use crate::{Result, dispatch};
use tokio::net::{TcpListener, TcpStream};
use tracing::{debug, error, info, instrument, warn};

/// KV 服务器配置
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// 监听地址
    pub addr: String,
    /// 最大并发连接数
    pub max_connections: usize,
    /// 连接超时时间(s)
    pub connection_timeout: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            addr: "127.0.0.1:9527".to_string(),
            max_connections: 1000,
            connection_timeout: 300,
        }
    }
}

/// KV 服务器
///
/// 基于 TCP 的异步服务器，处理客户端连接和命令请求
pub struct KvServer<S> {
    /// 存储后端
    storage: Arc<S>,
    /// 服务器配置
    config: ServerConfig,
}

impl<S> KvServer<S>
where
    S: Storage,
{
    /// 创建新的 KV 服务器
    ///
    /// # 参数
    /// * `storage` - 存储后端实现
    /// * `config` - 服务器配置
    pub fn new(storage: S, config: ServerConfig) -> Self {
        Self {
            storage: Arc::new(storage),
            config,
        }
    }

    /// 使用默认配置创建服务器
    pub fn with_default_config(storage: S) -> Self {
        Self::new(storage, ServerConfig::default())
    }

    pub async fn start(&self) -> Result<()> {
        let listener = TcpListener::bind(&self.config.addr).await.map_err(|e| {
            KvError::NetworkError(format!("绑定地址 {} 失败：{}", self.config.addr, e))
        })?;

        info!("🚀 KV Server 启动成功");
        info!("📡 监听地址: {}", self.config.addr);
        info!("🔗 最大连接数: {}", self.config.max_connections);
        info!("⏰ 连接超时: {}秒", self.config.connection_timeout);

        // 创建信号量来限制并发连接数
        let connection_semaphore =
            Arc::new(tokio::sync::Semaphore::new(self.config.max_connections));
        let mut connection_id = 0u64;

        loop {
            // 等待新连接
            match listener.accept().await {
                Ok((stream, addr)) => {
                    connection_id += 1;
                    let current_id = connection_id;

                    debug!("🔌 新连接 #{}: {}", current_id, addr);

                    // 检查是否到大连接数限制
                    match connection_semaphore.clone().try_acquire_owned() {
                        Ok(permit) => {
                            // 为每个连接创建独立的处理任务
                            let storage = Arc::clone(&self.storage);
                            let timeout = Duration::from_secs(self.config.connection_timeout);

                            tokio::spawn(async move {
                                let result =
                                    handle_connection(stream, storage, current_id, timeout).await;

                                if let Err(e) = result {
                                    warn!("❌ 连接 #{} 处理出错: {}", current_id, e);
                                }

                                debug!("🔌 连接 #{} 已关闭", current_id);

                                // 释放连接许可
                                drop(permit);
                            });
                        }
                        Err(_) => {
                            warn!(
                                "🚫 连接数已达上限 ({})，拒绝新连接: {}",
                                self.config.max_connections, addr
                            );
                            // 直接关闭连接
                            drop(stream);
                        }
                    }
                }
                Err(e) => {
                    error!("❌ 接受连接失败: {}", e);
                    // 短暂等待，避免快速失败循环
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }

    /// 获取服务器配置
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    /// 获取存储引用
    pub fn storage(&self) -> &Arc<S> {
        &self.storage
    }
}

#[instrument(skip(stream, storage))]
async fn handle_connection<S>(
    mut stream: TcpStream,
    storage: Arc<S>,
    connection_id: u64,
    timeout: Duration,
) -> Result<()>
where
    S: Storage,
{
    info!("🎯 开始处理连接 #{}", connection_id);

    // 设置连接超时
    let mut request_count = 0u64;

    loop {
        // 使用超时读取请求
        let frame_result = tokio::time::timeout(timeout, read_frame(&mut stream)).await;

        let frame = match frame_result {
            Ok(Ok(Some(frame))) => frame,
            Ok(Ok(None)) => {
                info!("🔌 连接 #{} 正常关闭", connection_id);
                break;
            }
            Ok(Err(e)) => {
                warn!("❌ 连接 #{} 读取帧失败: {}", connection_id, e);
                break;
            }
            Err(_) => {
                warn!("⏰ 连接 #{} 超时", connection_id);
                break;
            }
        };

        request_count += 1;
        debug!(
            "📥 连接 #{} 收到第 {} 个请求，大小: {} 字节",
            connection_id,
            request_count,
            frame.len()
        );

        // 解码请求
        let request = match decode_request(&frame) {
            Ok(req) => req,
            Err(e) => {
                warn!("❌ 连接 #{} 解码请求失败: {}", connection_id, e);

                // 发送错误响应
                let error_response = e.into();
                if let Err(send_err) = send_response(&mut stream, error_response).await {
                    warn!("❌ 连接 #{} 发送错误响应失败: {}", connection_id, send_err);
                    break;
                }
                continue;
            }
        };

        debug!(
            "🎯 连接 #{} 处理命令: {:?}",
            connection_id,
            get_command_name(&request)
        );

        // 处理命令
        let response = dispatch(request, storage.as_ref()).await;

        debug!("📤 连接 #{} 响应状态: {}", connection_id, response.status);

        // 发送响应
        if let Err(e) = send_response(&mut stream, response).await {
            warn!("❌ 连接 #{} 发送响应失败: {}", connection_id, e);
            break;
        }
    }

    info!(
        "✅ 连接 #{} 处理完成，共处理 {} 个请求",
        connection_id, request_count
    );
    Ok(())
}

/// 发送响应给客户端
async fn send_response(stream: &mut TcpStream, response: crate::CommandResponse) -> Result<()> {
    // 编码响应
    let encoded = encode_response(&response)?;

    // 发送响应帧
    write_frame(stream, &encoded).await?;

    Ok(())
}

/// 获取命令名称(用于日志)
fn get_command_name(request: &crate::CommandRequest) -> &'static str {
    use crate::pb::abi::command_request::RequestData;

    match &request.request_data {
        Some(RequestData::Hget(_)) => "HGET",
        Some(RequestData::Hgetall(_)) => "HGETALL",
        Some(RequestData::Hmget(_)) => "HMGET",
        Some(RequestData::Hset(_)) => "HSET",
        Some(RequestData::Hmset(_)) => "HMSET",
        Some(RequestData::Hdel(_)) => "HDEL",
        Some(RequestData::Hmdel(_)) => "HMDEL",
        Some(RequestData::Hexist(_)) => "HEXIST",
        Some(RequestData::Hmexist(_)) => "HMEXIST",
        None => "UNKNOWN",
    }
}

/// 服务器统计信息
#[derive(Debug, Default)]
pub struct ServerStats {
    /// 总连接数
    pub total_connections: u64,
    /// 当前活跃连接数
    pub active_connections: u64,
    /// 总请求数
    pub total_requests: u64,
    /// 成功响应数
    pub successful_responses: u64,
    /// 错误响应数
    pub error_responses: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CommandRequest, MemDb, Value};

    /// 创建测试服务器
    async fn create_test_server() -> KvServer<MemDb> {
        let storage = MemDb::new();
        let config = ServerConfig {
            addr: "127.0.0.1:0".to_string(), // 使用随机端口
            max_connections: 10,
            connection_timeout: 5,
        };
        KvServer::new(storage, config)
    }

    #[tokio::test]
    async fn test_server_creation() {
        let server = create_test_server().await;
        assert_eq!(server.config().max_connections, 10);
        assert_eq!(server.config().connection_timeout, 5);
    }

    #[tokio::test]
    async fn test_server_with_default_config() {
        let storage = MemDb::new();
        let server = KvServer::with_default_config(storage);

        assert_eq!(server.config().addr, "127.0.0.1:9527");
        assert_eq!(server.config().max_connections, 1000);
    }

    // 注意：由于完整的服务器测试需要实际的网络监听，
    // 这些测试在单元测试环境中可能会有问题。
    // 在实际项目中，我们应该创建集成测试来测试完整的网络功能。

    #[test]
    fn test_get_command_name() {
        let hget_request = CommandRequest::new_hget("test", "key");
        assert_eq!(get_command_name(&hget_request), "HGET");

        let hset_request = CommandRequest::new_hset("test", "key", Value::string("value"));
        assert_eq!(get_command_name(&hset_request), "HSET");

        let empty_request = CommandRequest { request_data: None };
        assert_eq!(get_command_name(&empty_request), "UNKNOWN");
    }

    #[tokio::test]
    async fn test_encode_decode_roundtrip() {
        use crate::network::frame::{
            decode_request, decode_response, encode_request, encode_response,
        };

        // 测试请求编解码
        let request = CommandRequest::new_hget("users", "alice");
        let encoded = encode_request(&request).unwrap();
        let decoded = decode_request(&encoded).unwrap();

        assert!(matches!(
            decoded.request_data,
            Some(crate::pb::abi::command_request::RequestData::Hget(_))
        ));

        // 测试响应编解码
        let response = crate::CommandResponse::ok(vec![Value::string("test")]);
        let encoded = encode_response(&response).unwrap();
        let decoded = decode_response(&encoded).unwrap();

        assert_eq!(decoded.status, 200);
        assert_eq!(decoded.values.len(), 1);
    }
}
