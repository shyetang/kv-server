//! Protocol Buffers 生成的代码及扩展
//!
//! 此模块包含生成的protobuf代码以及用于处理协议消息的额外便捷方法。

pub mod abi {
    // 包含生成的protobuf代码
    include!("abi.rs");
}

use abi::*;

impl CommandRequest {
    /// 创建一个新的 HGET 命令
    pub fn new_hget(table: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hget(Hget {
                table: table.into(),
                key: key.into(),
            })),
        }
    }

    /// 创建一个新的 HSET 命令
    pub fn new_hset(table: impl Into<String>, key: impl Into<String>, value: Value) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hset(Hset {
                table: table.into(),
                pair: Some(Kvpair {
                    key: key.into(),
                    value: Some(value),
                }),
            })),
        }
    }

    /// 创建一个新的 HGETALL 命令
    pub fn new_hgetall(table: impl Into<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hgetall(Hgetall {
                table: table.into(),
            })),
        }
    }

    /// 创建一个新的 HMGET 命令
    pub fn new_hmget(table: impl Into<String>, keys: Vec<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hmget(Hmget {
                table: table.into(),
                keys,
            })),
        }
    }

    /// 创建一个新的 HMSET 命令
    pub fn new_hmset(table: impl Into<String>, pairs: Vec<Kvpair>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hmset(Hmset {
                table: table.into(),
                pairs,
            })),
        }
    }

    /// 创建一个新的 HDEL 命令
    pub fn new_hdel(table: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hdel(Hdel {
                table: table.into(),
                key: key.into(),
            })),
        }
    }

    /// 创建一个新的 HMDel 命令
    pub fn new_hmdel(table: impl Into<String>, keys: Vec<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hmdel(Hmdel {
                table: table.into(),
                keys,
            })),
        }
    }
    /// 创建一个新的 HEXIST 命令
    pub fn new_hexist(table: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hexist(Hexist {
                table: table.into(),
                key: key.into(),
            })),
        }
    }

    /// 创建一个新的 HMEXIST 命令
    pub fn new_hmexist(table: impl Into<String>, keys: Vec<String>) -> Self {
        Self {
            request_data: Some(command_request::RequestData::Hmexist(Hmexist {
                table: table.into(),
                keys,
            })),
        }
    }
}

impl CommandResponse {
    /// 创建包含值的成功响应
    pub fn ok(values: Vec<Value>) -> Self {
        Self {
            status: 200,
            message: String::new(),
            values,
            pairs: vec![],
        }
    }

    /// 创建包含键值对的成功响应
    pub fn ok_with_pairs(pairs: Vec<Kvpair>) -> Self {
        Self {
            status: 200,
            message: String::new(),
            values: vec![],
            pairs,
        }
    }

    /// 创建一个空的成功响应
    pub fn ok_empty() -> Self {
        Self {
            status: 200,
            message: String::new(),
            values: vec![],
            pairs: vec![],
        }
    }

    /// 创建一个错误响应
    pub fn error(status: u32, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            values: vec![],
            pairs: vec![],
        }
    }

    /// 检查此响应是否表示成功
    pub fn is_ok(&self) -> bool {
        self.status >= 200 && self.status < 300
    }

    /// 检查此响应是否表示错误
    pub fn is_error(&self) -> bool {
        !self.is_ok()
    }
}

impl Value {
    /// 创建一个字符串值
    pub fn string(s: impl Into<String>) -> Self {
        Self {
            value: Some(value::Value::String(s.into())),
        }
    }

    /// 创建一个二进制值
    pub fn binary(data: impl Into<Vec<u8>>) -> Self {
        Self {
            value: Some(value::Value::Binary(data.into())),
        }
    }

    /// 创建一个整数值
    pub fn integer(i: i64) -> Self {
        Self {
            value: Some(value::Value::Integer(i)),
        }
    }

    /// 创建一个浮点值
    pub fn float(f: f64) -> Self {
        Self {
            value: Some(value::Value::Float(f)),
        }
    }

    /// 创建一个布尔值
    pub fn bool(b: bool) -> Self {
        Self {
            value: Some(value::Value::Bool(b)),
        }
    }

    /// 获取此值的类型名称
    pub fn type_name(&self) -> &str {
        match &self.value {
            Some(value::Value::String(_)) => "string",
            Some(value::Value::Binary(_)) => "binary",
            Some(value::Value::Integer(_)) => "integer",
            Some(value::Value::Float(_)) => "float",
            Some(value::Value::Bool(_)) => "bool",
            None => "empty",
        }
    }
}

impl Kvpair {
    /// 创建一个新的键值对
    pub fn new(key: impl Into<String>, value: Value) -> Self {
        Self {
            key: key.into(),
            value: Some(value),
        }
    }
}

// 从单值转换为CommandResponse
impl From<Value> for CommandResponse {
    fn from(value: Value) -> Self {
        CommandResponse::ok(vec![value])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pb::abi::CommandRequest;
    use prost::Message;

    #[test]
    fn test_command_request_builders() {
        let req = CommandRequest::new_hget("users", "alice");
        assert!(matches!(
            req.request_data,
            Some(command_request::RequestData::Hget(_))
        ));

        let req = CommandRequest::new_hset("users", "bob", Value::string("Bob Smith"));
        assert!(matches!(
            req.request_data,
            Some(command_request::RequestData::Hset(_))
        ));

        let req = CommandRequest::new_hmget("users", vec!["alice".to_string(), "bob".to_string()]);
        assert!(matches!(
            req.request_data,
            Some(command_request::RequestData::Hmget(_))
        ));
    }

    #[test]
    fn test_command_response_builders() {
        let resp = CommandResponse::ok(vec![Value::string("test")]);
        assert!(resp.is_ok());
        assert_eq!(resp.status, 200);
        assert_eq!(resp.values.len(), 1);

        let resp = CommandResponse::error(404, "Not found");
        assert!(resp.is_error());
        assert_eq!(resp.status, 404);
        assert_eq!(resp.message, "Not found");
    }

    #[test]
    fn test_value_builders() {
        let v = Value::string("hello");
        assert_eq!(v.type_name(), "string");

        let v = Value::integer(42);
        assert_eq!(v.type_name(), "integer");

        let v = Value::bool(true);
        assert_eq!(v.type_name(), "bool");
    }

    #[test]
    fn test_protobuf_serialization() {
        // 测试 CommandRequest 的序列化和反序列化
        let request = CommandRequest::new_hget("users", "alice");

        // 序列化
        let mut buf = Vec::new();
        request.encode(&mut buf).expect("编码失败");
        assert!(!buf.is_empty());

        // 反序列化
        let decoded = CommandRequest::decode(&buf[..]).expect("解码失败");
        assert!(matches!(
            decoded.request_data,
            Some(command_request::RequestData::Hget(_))
        ));

        if let Some(command_request::RequestData::Hget(hget)) = decoded.request_data {
            assert_eq!(hget.table, "users");
            assert_eq!(hget.key, "alice")
        }
    }

    #[test]
    fn test_command_response_serialization() {
        // 测试 CommandResponse 序列化
        let response = CommandResponse::ok(vec![Value::string("test_value")]);

        // 序列化
        let mut buf = Vec::new();
        response.encode(&mut buf).expect("编码失败");
        assert!(!buf.is_empty());

        // 反序列化
        let decoded = CommandResponse::decode(&buf[..]).expect("解码失败");
        assert_eq!(decoded.status, 200);
        assert_eq!(decoded.values.len(), 1);
    }

    #[test]
    fn test_all_command_types() {
        // 测试所有命令类型都能正常创建
        let commands = vec![
            CommandRequest::new_hget("t1", "k1"),
            CommandRequest::new_hset("t1", "k1", Value::string("v1")),
            CommandRequest::new_hgetall("t1"),
            CommandRequest::new_hmget("t1", vec!["k1".to_string(), "k2".to_string()]),
            CommandRequest::new_hmset("t1", vec![Kvpair::new("k1", Value::string("v1"))]),
            CommandRequest::new_hdel("t1", "k1"),
            CommandRequest::new_hmdel("t1", vec!["k1".to_string(), "k2".to_string()]),
            CommandRequest::new_hexist("t1", "k1"),
            CommandRequest::new_hmexist("t1", vec!["k1".to_string(), "k2".to_string()]),
        ];

        for cmd in commands {
            // 每个命令都应该能够序列化
            let mut buf = Vec::new();
            cmd.encode(&mut buf).expect("编码命令失败");
            assert!(!buf.is_empty());

            // 并且能够反序列化
            let _decoded = CommandRequest::decode(&buf[..]).expect("解码命令失败");
        }
    }

    #[test]
    #[deny(clippy::approx_constant)]
    fn test_value_types() {
        // 测试所有 Value 类型
        let values = vec![
            Value::string("hello"),
            Value::binary(vec![1, 2, 3, 4]),
            Value::integer(42),
            Value::float(3.14),
            Value::bool(true),
        ];

        for value in values {
            // 测试类型名称
            assert!(!value.type_name().is_empty());

            // 测试序列化
            let mut buf = Vec::new();
            value.encode(&mut buf).expect("编码value失败");

            // 测试反序列化
            let _decoded = Value::decode(&buf[..]).expect("解码value失败");
        }
    }

    #[test]
    fn test_kvpair_creation() {
        let pair = Kvpair::new("test_key", Value::string("test_value"));
        assert_eq!(pair.key, "test_key");
        assert!(pair.value.is_some());

        if let Some(value) = pair.value {
            assert_eq!(value.type_name(), "string");
        }
    }

    #[test]
    fn test_response_status_checks() {
        let ok_response = CommandResponse::ok(vec![]);
        assert!(ok_response.is_ok());
        assert!(!ok_response.is_error());

        let error_response = CommandResponse::error(404, "Not found");
        assert!(!error_response.is_ok());
        assert!(error_response.is_error());

        let server_error = CommandResponse::error(500, "Internal error");
        assert!(server_error.is_error());
    }
}
