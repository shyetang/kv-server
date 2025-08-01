//! KV Server - 使用 Rust 构建的高性能键值服务器
//!
//! 此 crate 提供了一个灵活、可扩展的键值服务器，具有以下特性：
//! - 支持基于哈希的操作（HGET、HSET、HDEL 等）
//! - 可插拔的存储后端
//! - 全面支持 async/await
//! - 基于 Protocol Buffers 的协议
//! - 可扩展的钩子系统

pub mod error;
pub mod network;
pub mod pb;
pub mod service;
pub mod storage;

pub use error::{KvError, Result};
pub use pb::abi::{CommandRequest, CommandResponse, Kvpair, Value};
pub use service::{CommandService, dispatch};
pub use storage::{MemDb, Storage};

// 版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert_ne!(VERSION, "");
    }

    #[test]
    fn test_error_integration() {
        // 测试错误类型是否正确导出
        let err = KvError::not_found("test_table", "test_key");
        assert_eq!(err.status_code(), 404);

        // 测试转换为 CommandResponse
        let response: CommandResponse = err.into();
        assert_eq!(response.status, 404);
        assert!(!response.message.is_empty());
    }

    #[tokio::test]
    async fn test_storage_integration() {
        // 测试存储抽象是否正确导出
        let storage = MemDb::new();

        // 测试基本操作
        let table = "integration_test";
        let key = "test_key";
        let value = Value::string("test_value");

        // 设置值
        let old_value = storage
            .set(table, key.to_string(), value.clone())
            .await
            .unwrap();
        assert!(old_value.is_none());

        // 获取值
        let retrieved = storage.get(table, key).await.unwrap();
        assert!(retrieved.is_some());

        // 检查存在性
        let exists = storage.contains(table, key).await.unwrap();
        assert!(exists);

        // 获取统计信息
        let (table_count, pair_count) = storage.stats().await;
        assert_eq!(table_count, 1);
        assert_eq!(pair_count, 1);
    }

    #[tokio::test]
    async fn test_command_service_integration() {
        // 测试命令服务系统集成
        let storage = MemDb::new();
        let table = "command_test";
        let key = "test_key";
        let value = Value::string("test_value");

        // 测试 HSET 命令
        let set_request = CommandRequest::new_hset(table, key, value.clone());
        let set_response = dispatch(set_request, &storage).await;
        assert_eq!(set_response.status, 200);

        // 测试 HGET 命令
        let get_request = CommandRequest::new_hget(table, key);
        let get_response = dispatch(get_request, &storage).await;
        assert_eq!(get_response.status, 200);
        assert_eq!(get_response.values.len(), 1);
        assert_eq!(get_response.values[0].type_name(), "string");

        // 测试 HEXIST 命令
        let exist_request = CommandRequest::new_hexist(table, key);
        let exist_response = dispatch(exist_request, &storage).await;
        assert_eq!(exist_response.status, 200);
        assert_eq!(exist_response.values.len(), 1);

        // 检查返回的是布尔值 true
        if let Some(pb::abi::value::Value::Bool(exists)) = &exist_response.values[0].value {
            assert!(*exists);
        } else {
            panic!("期望 HEXIST 返回布尔值");
        }

        // 测试 HDEL 命令
        let del_request = CommandRequest::new_hdel(table, key);
        let del_response = dispatch(del_request, &storage).await;
        assert_eq!(del_response.status, 200);
        assert_eq!(del_response.values.len(), 1);

        // 验证键确实被删除了
        let get_after_del = CommandRequest::new_hget(table, key);
        let response_after_del = dispatch(get_after_del, &storage).await;
        assert_eq!(response_after_del.status, 404); // 应该是 Not Found
    }

    #[tokio::test]
    async fn test_full_system_integration() {
        // 测试完整系统的端到端功能
        let storage = MemDb::new();

        // 场景：用户管理系统
        let users_table = "users";

        // 1. 添加用户
        let add_alice =
            CommandRequest::new_hset(users_table, "alice", Value::string("Alice Smith"));
        let add_bob = CommandRequest::new_hset(users_table, "bob", Value::string("Bob Jones"));

        let alice_response = dispatch(add_alice, &storage).await;
        let bob_response = dispatch(add_bob, &storage).await;

        assert_eq!(alice_response.status, 200);
        assert_eq!(bob_response.status, 200);

        // 2. 获取所有用户
        let get_all = CommandRequest::new_hgetall(users_table);
        let all_users = dispatch(get_all, &storage).await;

        assert_eq!(all_users.status, 200);
        assert_eq!(all_users.pairs.len(), 2);

        // 3. 检查用户存在性
        let check_alice = CommandRequest::new_hexist(users_table, "alice");
        let check_charlie = CommandRequest::new_hexist(users_table, "charlie");

        let alice_exists = dispatch(check_alice, &storage).await;
        let charlie_exists = dispatch(check_charlie, &storage).await;

        assert_eq!(alice_exists.status, 200);
        assert_eq!(charlie_exists.status, 200);

        // Alice 应该存在，Charlie 不应该存在
        if let Some(pb::abi::value::Value::Bool(exists)) = &alice_exists.values[0].value {
            assert!(*exists);
        }
        if let Some(pb::abi::value::Value::Bool(exists)) = &charlie_exists.values[0].value {
            assert!(!*exists);
        }

        // 4. 删除用户
        let delete_bob = CommandRequest::new_hdel(users_table, "bob");
        let delete_response = dispatch(delete_bob, &storage).await;

        assert_eq!(delete_response.status, 200);

        // 5. 验证删除后的状态
        let final_users = CommandRequest::new_hgetall(users_table);
        let final_response = dispatch(final_users, &storage).await;

        assert_eq!(final_response.status, 200);
        assert_eq!(final_response.pairs.len(), 1);
        assert_eq!(final_response.pairs[0].key, "alice");
    }
}
