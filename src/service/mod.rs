//! 命令服务层
//!
//! 定义了命令处理的抽象接口和具体实现，负责将客户端请求转换为存储操作
use crate::{CommandRequest, CommandResponse, Storage};
use async_trait::async_trait;
pub mod command_service;

/// 命令服务 trait
///
/// 定义了处理客户端命令的统一接口。每个具体的命令都应该实现这个 trait，
/// 这样可以确保所有命令都有一致的处理方式和错误处理。
///
/// # 设计原则
/// - **统一接口**：所有命令都通过相同的 `execute` 方法处理
/// - **存储无关**：通过 Storage trait 抽象，不依赖具体存储实现
/// - **异步处理**：支持高并发的异步操作
/// - **错误安全**：统一的错误处理和响应格式
///
/// # 示例
/// ```rust
/// use kv_server::{CommandService, Storage, MemDb};
/// use kv_server::pb::abi::Hget;
///
/// #[tokio::main]
/// async fn main() {
///     let storage = MemDb::new();
///     let command = Hget {
///         table: "users".to_string(),
///         key: "alice".to_string(),
///     };
///
///     let response = command.execute(&storage).await;
///     println!("响应: {:?}", response);
/// }
/// ```
#[async_trait]
pub trait CommandService {
    /// 执行命令并返回响应
    ///
    /// # 参数
    /// * `self` - 命令本身，包含执行所需的所有参数
    /// * `store` - 存储接口，用于数据的读写操作
    ///
    /// # 返回
    /// * `CommandResponse` - 统一的命令响应，包含状态码、消息和数据
    ///
    /// # 错误处理
    /// 此方法不返回 Result，而是将所有错误都转换为相应的 CommandResponse。
    /// 这样简化了调用方的错误处理逻辑。
    async fn execute(self, store: &dyn Storage) -> CommandResponse;
}

pub async fn dispatch(cmd: CommandRequest, store: &dyn Storage) -> CommandResponse {
    match cmd.request_data {
        Some(request_data) => {
            use crate::pb::abi::command_request::RequestData;

            match request_data {
                RequestData::Hget(param) => param.execute(store).await,
                RequestData::Hset(param) => param.execute(store).await,
                RequestData::Hgetall(param) => param.execute(store).await,
                RequestData::Hmget(param) => param.execute(store).await,
                RequestData::Hmset(param) => param.execute(store).await,
                RequestData::Hdel(param) => param.execute(store).await,
                RequestData::Hmdel(param) => param.execute(store).await,
                RequestData::Hmexist(param) => param.execute(store).await,
                RequestData::Hexist(param) => param.execute(store).await,
            }
        }
        None => {
            // 请求没有数据
            use crate::KvError;
            KvError::invalid_command("请求中没有命令数据").into()
        }
    }
}
