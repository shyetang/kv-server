//! KV Server 错误处理模块
//!
//! 定义了所有可能的错误类型，并提供与 CommandResponse 的转换

use crate::pb::abi::CommandResponse;

/// KV Server 的结果类型别名
pub type Result<T> = std::result::Result<T, KvError>;

/// KV Server 的错误类型
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum KvError {
    /// 指定的键在表中不存在
    #[error("键 '{key}' 在表 '{table}' 中不存在")]
    NotFound { table: String, key: String },

    /// 指定的表不存在
    #[error("表 '{table}' 不存在")]
    TableNotFound { table: String },

    /// 无效的命令或参数
    #[error("无效的命令 '{0}'")]
    InvalidCommand(String),

    /// 无效的值类型
    #[error("无效的值类型，期望 '{expected}'，实际 '{actual}'")]
    InvalidValueType { expected: String, actual: String },

    /// 存储层错误
    #[error("存储层错误：{0}")]
    StorageError(String),

    /// 网络相关错误
    #[error("网络错误：{0}")]
    NetworkError(String),

    /// 序列化/反序列化错误
    #[error("序列化错误：{0}")]
    SerializationError(String),

    /// 内部服务器错误
    #[error("内部错误：{0}")]
    InternalError(String),

    /// 不支持的操作
    #[error("不支持的操作：{0}")]
    UnsupportedOperation(String),
}

impl KvError {
    /// 创建一个 NotFound 错误的便利方法
    pub fn not_found(table: impl Into<String>, key: impl Into<String>) -> Self {
        Self::NotFound {
            table: table.into(),
            key: key.into(),
        }
    }

    /// 创建一个 TableNotFound 错误的便利方法
    pub fn table_not_found(table: impl Into<String>) -> Self {
        Self::TableNotFound {
            table: table.into(),
        }
    }

    /// 创建一个 InvalidCommand 错误的便利方法
    pub fn invalid_command(msg: impl Into<String>) -> Self {
        Self::InvalidCommand(msg.into())
    }

    /// 创建一个 StorageError 错误的便利方法
    pub fn storage_error(msg: impl Into<String>) -> Self {
        Self::StorageError(msg.into())
    }

    /// 创建一个 InternalError 错误的便利方法
    pub fn internal_error(msg: impl Into<String>) -> Self {
        Self::InternalError(msg.into())
    }

    /// 获取错误对应的 HTTP 状态码
    pub fn status_code(&self) -> u32 {
        match self {
            KvError::NotFound { .. } | KvError::TableNotFound { .. } => 404,
            KvError::InvalidCommand(_) | KvError::InvalidValueType { .. } => 400,
            KvError::UnsupportedOperation(_) => 405,
            KvError::StorageError(_)
            | KvError::NetworkError(_)
            | KvError::SerializationError(_)
            | KvError::InternalError(_) => 500,
        }
    }

    /// 判断是否为客户端错误（4xx)
    pub fn is_client_error(&self) -> bool {
        let code = self.status_code();
        // code >= 400 && code < 500
        (400..500).contains(&code)
    }

    /// 判断是否为服务端错误（5xx)
    pub fn is_server_error(&self) -> bool {
        self.status_code() >= 500
    }
}

/// 将 KvError 转换为 CommandResponse
impl From<KvError> for CommandResponse {
    fn from(err: KvError) -> Self {
        CommandResponse {
            status: err.status_code(),
            message: err.to_string(),
            values: vec![],
            pairs: vec![],
        }
    }
}

/// 支持从 std::io::Error 转换为 KvError
impl From<std::io::Error> for KvError {
    fn from(err: std::io::Error) -> Self {
        KvError::NetworkError(err.to_string())
    }
}

/// 支持从 prost::DecodeError 转换为 KvError
impl From<prost::DecodeError> for KvError {
    fn from(err: prost::DecodeError) -> Self {
        KvError::SerializationError(format!("Protobuf 解码错误：{err}"))
    }
}

/// 支持从 prost::EncodeError 转换为 KvError
impl From<prost::EncodeError> for KvError {
    fn from(err: prost::EncodeError) -> Self {
        KvError::SerializationError(format!("Protobuf 编码错误：{err}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pb::abi::CommandResponse;

    #[test]
    fn test_error_creation() {
        // 测试便利构造方法
        let err = KvError::not_found("users", "alice");
        assert_eq!(err.status_code(), 404);
        assert!(err.is_client_error());
        assert!(!err.is_server_error());

        let err = KvError::invalid_command("命令格式错误");
        assert_eq!(err.status_code(), 400);

        let err = KvError::internal_error("数据库连接失败");
        assert_eq!(err.status_code(), 500);
        assert!(err.is_server_error());
    }

    #[test]
    fn test_error_status_code() {
        // 测试错误状态码
        let test_cases = vec![
            (KvError::not_found("t1", "k1"), 404),
            (KvError::table_not_found("t1"), 404),
            (KvError::invalid_command("test"), 400),
            (
                KvError::InvalidValueType {
                    expected: "string".to_string(),
                    actual: "number".to_string(),
                },
                400,
            ),
            (KvError::storage_error("磁盘空间不足"), 500),
            (KvError::internal_error("意外错误"), 500),
        ];

        for (err, expected_status) in test_cases {
            assert_eq!(err.status_code(), expected_status);
        }
    }

    #[test]
    fn test_error_to_command_response() {
        // 测试错误到 CommandResponse 的转换
        let err = KvError::not_found("t1", "k1");
        let response: CommandResponse = err.into();
        assert_eq!(response.status, 404);
        assert_eq!(response.message, "键 'k1' 在表 't1' 中不存在");
        assert!(response.values.is_empty());
        assert!(response.pairs.is_empty());
    }

    #[test]
    fn test_error_classification() {
        // 客户端错误
        let client_errors = vec![
            KvError::not_found("t1", "k1"),
            KvError::invalid_command("test"),
        ];

        for err in client_errors {
            assert!(err.is_client_error());
            assert!(!err.is_server_error());
        }

        // 服务端错误
        let server_errors = vec![
            KvError::storage_error("tests]"),
            KvError::internal_error("test"),
        ];

        for err in server_errors {
            assert!(!err.is_client_error());
            assert!(err.is_server_error());
        }
    }

    #[test]
    fn test_error_display() {
        // 测试错误的显示
        let err = KvError::not_found("t1", "k1");
        let error_message = err.to_string();
        assert!(error_message.contains("键"));
        assert!(error_message.contains("t1"));
        assert!(error_message.contains("k1"));
    }

    #[test]
    fn test_error_equality() {
        // 测试错误的相等性
        let err1 = KvError::not_found("t1", "k1");
        let err2 = KvError::not_found("t1", "k1");
        let err3 = KvError::not_found("t2", "k1");
        assert_eq!(err1, err2);
        assert_ne!(err1, err3);
    }

    #[test]
    fn test_error_from_io_error() {
        // 测试从 std::io::Error 转换为 KvError
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "权限不足");
        let kv_err = io_err.into();
        assert!(matches!(kv_err, KvError::NetworkError(_)));
        assert_eq!(kv_err.status_code(), 500);
    }

    #[test]
    fn test_incalid_value_type_error() {
        let err = KvError::InvalidValueType {
            expected: "string".to_string(),
            actual: "number".to_string(),
        };
        let error_message = err.to_string();
        assert!(error_message.contains("string"));
        assert!(error_message.contains("number"));
        assert_eq!(err.status_code(), 400);
    }
}
