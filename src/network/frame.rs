//! 网络消息帧处理
//!
//! 处理 TCP 连接上的消息序列化和反序列化

use crate::{CommandRequest, CommandResponse, KvError, Result};
use bytes::BytesMut;
use prost::Message;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tracing::{debug, warn};

/// 消息帧的最大长度（1MB)
const MAX_FRAME_SIZE: usize = 1024 * 1024;

/// 帧编解码器
///
/// 负责在 TCP 连接上发送和接收 protobuf 消息。
/// 使用长度前缀协议：[长度:4字节][数据:N字节]
pub struct FrameCodec;

impl FrameCodec {
    /// 创建新的帧编解码器
    pub fn new() -> Self {
        Self
    }
}

impl Default for FrameCodec {
    fn default() -> Self {
        Self::new()
    }
}

/// 从异步读取器中读取一个完整的消息帧
///
/// # 协议格式
/// ```
/// +--------+--------+
/// | 长度   | 数据    |
/// | 4字节  | N字节   |
/// +--------+--------+
/// ```
///
/// # 参数
/// * `stream` - 异步读取器
///
/// # 返回
/// * `Ok(Some(bytes))` - 成功读取到完整帧
/// * `Ok(None)` - 连接已关闭
/// * `Err(KvError)` - 读取出错
pub async fn read_frame<R>(stream: &mut R) -> Result<Option<BytesMut>>
where
    R: AsyncRead + Unpin,
{
    // 读取长度字段（4字节）
    let mut length_buf = [0u8; 4];
    if let Err(e) = stream.read_exact(&mut length_buf).await {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            debug!("连接已关闭");
            return Ok(None);
        }
        warn!("读取长度字段失败：{}", e);
        return Err(KvError::NetworkError(format!("读取长度字段失败：{e}")));
    }

    // 解析长度
    let length = u32::from_be_bytes(length_buf) as usize;

    // 检查长度是否合理
    if length == 0 {
        debug!("收到空帧");
        return Ok(Some(BytesMut::new()));
    }

    if length > MAX_FRAME_SIZE {
        warn!("帧长度超过限制：{} > {}", length, MAX_FRAME_SIZE);
        return Err(KvError::NetworkError(format!(
            "帧长度超过限制：{} 字节",
            length
        )));
    }

    // 读取数据部分
    let mut data_buf = vec![0u8; length];
    if let Err(e) = stream.read_exact(&mut data_buf).await {
        warn!("读取数据部分失败：{}", e);
        return Err(KvError::NetworkError(format!("读取数据失败：{}", e)));
    }

    debug!("成功读取 {} 字节的帧", length);
    Ok(Some(BytesMut::from(&data_buf[..])))
}

/// 向异步写入器写入一个消息帧
///
/// # 参数
/// * `stream` - 异步写入器
/// * `data` - 要写入的数据
///
/// # 返回
/// * `Ok(())` - 写入成功
/// * `Err(KvError)` - 写入失败
pub async fn write_frame<W>(stream: &mut W, data: &[u8]) -> Result<()>
where
    W: AsyncWrite + Unpin,
{
    let length = data.len();

    // 检查长度限制
    if length > MAX_FRAME_SIZE {
        return Err(KvError::NetworkError(format!(
            "帧长度超过限制： {} 字节",
            length
        )));
    }

    // 写入长度字段(4字节，大端序)
    let length_bytes = (length as u32).to_be_bytes();
    if let Err(e) = stream.write_all(&length_bytes).await {
        warn!("写入长度字段失败： {}", e);
        return Err(KvError::NetworkError(format!("写入长度字段失败：{}", e)));
    }

    // 写入数据部分
    if let Err(e) = stream.write_all(data).await {
        warn!("写入数据失败： {}", e);
        return Err(KvError::NetworkError(format!("写入数据失败：{}", e)));
    }

    // 确保数据被发送
    if let Err(e) = stream.flush().await {
        warn!("刷新写入缓冲失败：{}", e);
        return Err(KvError::NetworkError(format!("刷新缓冲失败：{}", e)));
    }

    Ok(())
}

/// 从字节流中解码 CommandRequest
///
/// # 参数
/// * `buf` - 包含 protobuf 数据的字节缓冲区
///
/// # 返回
/// * `Ok(CommandRequest)` - 解码成功
/// * `Err(KvError)` - 解码失败
pub fn decode_request(buf: &[u8]) -> Result<CommandRequest> {
    match CommandRequest::decode(buf) {
        Ok(request) => {
            debug!("成功解码 CommandRequest,大小：{} 字节", buf.len());
            Ok(request)
        }
        Err(e) => {
            warn!("解码 CommandRequest 失败：{}", e);
            Err(KvError::SerializationError(format!(
                "解码 CommandRequest 失败：{}",
                e
            )))
        }
    }
}

/// 将 CommandResponse 编码为字节流
///
/// # 参数
/// * `response` - 要编码的响应
///
/// # 返回
/// * `Ok(Vec<u8>)` - 编码后的字节数据
/// * `Err(KvError)` - 编码失败
pub fn encode_response(response: &CommandResponse) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    match response.encode(&mut buf) {
        Ok(()) => {
            debug!("成功编码 CommandResponse,大小：{} 字节", buf.len());
            Ok(buf)
        }
        Err(e) => {
            debug!("编码 CommandResponse 失败：{}", e);
            Err(KvError::SerializationError(format!(
                "编码 CommandResponse 失败：{}",
                e
            )))
        }
    }
}

/// 从字节流中解码 CommandResponse（用于客户端）
pub fn decode_response(buf: &[u8]) -> Result<CommandResponse> {
    match CommandResponse::decode(buf) {
        Ok(response) => {
            debug!("成功解码 CommandResponse,大小：{} 字节", buf.len());
            Ok(response)
        }
        Err(e) => {
            warn!("解码 CommandResponse 失败: {}", e);
            Err(KvError::SerializationError(format!(
                "解码 CommandResponse 失败: {}",
                e
            )))
        }
    }
}

/// 将 CommandRequest 编码为字节流（用于客户端）
pub fn encode_request(request: &CommandRequest) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    match request.encode(&mut buf) {
        Ok(()) => {
            debug!("成功编码 CommandRequest，大小: {} 字节", buf.len());
            Ok(buf)
        }
        Err(e) => {
            warn!("编码 CommandRequest 失败: {}", e);
            Err(KvError::SerializationError(format!(
                "编码 CommandRequest 失败: {}",
                e
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CommandRequest, Value};
    use std::io::Cursor;

    #[tokio::test]
    async fn test_frame_codec_basic() {
        // 测试数据
        let test_data = b"Hello, World!";
        let mut buffer = Vec::new();

        // 写入帧
        write_frame(&mut buffer, test_data).await.unwrap();

        // 检查写入的数据格式
        assert_eq!(buffer.len(), 4 + test_data.len());
        assert_eq!(&buffer[0..4], &(test_data.len() as u32).to_be_bytes());
        assert_eq!(&buffer[4..], test_data);

        // 读取帧
        let mut cursor = Cursor::new(buffer);
        let result = read_frame(&mut cursor).await.unwrap();

        assert!(result.is_some());
        assert_eq!(&result.unwrap()[..], test_data);
    }

    #[tokio::test]
    async fn test_frame_codec_empty_frame() {
        let mut buffer = Vec::new();

        // 写入空帧
        write_frame(&mut buffer, &[]).await.unwrap();

        // 读取空帧
        let mut cursor = Cursor::new(buffer);
        let result = read_frame(&mut cursor).await.unwrap();

        assert!(result.is_some());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn test_frame_codec_large_frame() {
        // 创建一个大帧（但在限制内）
        let test_data = vec![0u8; 1024];
        let mut buffer = Vec::new();

        write_frame(&mut buffer, &test_data).await.unwrap();

        let mut cursor = Cursor::new(buffer);
        let result = read_frame(&mut cursor).await.unwrap();

        assert!(result.is_some());
        assert_eq!(result.unwrap().len(), 1024);
    }

    #[tokio::test]
    async fn test_frame_codec_oversized_frame() {
        let test_data = vec![0u8; MAX_FRAME_SIZE + 1];
        let mut buffer = Vec::new();

        // 写入超大帧应该失败
        let result = write_frame(&mut buffer, &test_data).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), KvError::NetworkError(_)));
    }

    #[tokio::test]
    async fn test_frame_codec_connection_closed() {
        let buffer = Vec::new(); // 空缓冲区模拟关闭的连接
        let mut cursor = Cursor::new(buffer);

        let result = read_frame(&mut cursor).await.unwrap();
        assert!(result.is_none()); // 应该返回 None 表示连接关闭
    }

    #[tokio::test]
    async fn test_protobuf_encode_decode() {
        // 创建测试请求
        let request = CommandRequest::new_hget("users", "alice");

        // 编码
        let encoded = encode_request(&request).unwrap();
        assert!(!encoded.is_empty());

        // 解码
        let decoded = decode_request(&encoded).unwrap();

        // 验证解码结果
        assert!(matches!(
            decoded.request_data,
            Some(crate::pb::abi::command_request::RequestData::Hget(_))
        ));
    }

    #[tokio::test]
    async fn test_protobuf_response_encode_decode() {
        // 创建测试响应
        let response = CommandResponse::ok(vec![Value::string("test_value")]);

        // 编码
        let encoded = encode_response(&response).unwrap();
        assert!(!encoded.is_empty());

        // 解码
        let decoded = decode_response(&encoded).unwrap();

        // 验证解码结果
        assert_eq!(decoded.status, 200);
        assert_eq!(decoded.values.len(), 1);
    }

    #[tokio::test]
    async fn test_invalid_protobuf_data() {
        // 测试无效的 protobuf 数据
        let invalid_data = b"this is not protobuf data";

        let result = decode_request(invalid_data);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            KvError::SerializationError(_)
        ));
    }

    #[tokio::test]
    async fn test_end_to_end_frame_with_protobuf() {
        // 端到端测试：创建请求 -> 编码 -> 写入帧 -> 读取帧 -> 解码
        let request = CommandRequest::new_hset("users", "bob", Value::string("Bob Jones"));

        // 编码请求
        let encoded_request = encode_request(&request).unwrap();

        // 写入帧
        let mut buffer = Vec::new();
        write_frame(&mut buffer, &encoded_request).await.unwrap();

        // 读取帧
        let mut cursor = Cursor::new(buffer);
        let frame_data = read_frame(&mut cursor).await.unwrap().unwrap();

        // 解码请求
        let decoded_request = decode_request(&frame_data).unwrap();

        // 验证请求内容
        if let Some(crate::pb::abi::command_request::RequestData::Hset(hset)) =
            decoded_request.request_data
        {
            assert_eq!(hset.table, "users");
            assert!(hset.pair.is_some());
            if let Some(pair) = hset.pair {
                assert_eq!(pair.key, "bob");
            }
        } else {
            panic!("期望得到 HSET 命令");
        }
    }
}
