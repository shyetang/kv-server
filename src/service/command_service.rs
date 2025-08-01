//! 具体命令实现
//!
//! 实现了各种 HASH 操作命令的具体逻辑

use crate::pb::abi::*;
use crate::{CommandResponse, CommandService, KvError, Storage};
use async_trait::async_trait;

// ==================== HGET 命令 ====================

/// HGET 命令实现
///
/// 从指定的哈希表中获取一个键的值
#[async_trait]
impl CommandService for Hget {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        match store.get(&self.table, &self.key).await {
            Ok(Some(value)) => CommandResponse::ok(vec![value]),
            Ok(None) => KvError::not_found(&self.table, &self.key).into(),
            Err(e) => e.into(),
        }
    }
}

// ==================== HSET 命令 ====================

/// HSET 命令实现
///
/// 在指定的哈希表中设置一个键值对
#[async_trait]
impl CommandService for Hset {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        match self.pair {
            Some(pair) => {
                match pair.value {
                    Some(value) => {
                        match store.set(&self.table, pair.key, value).await {
                            Ok(old_value) => {
                                // 如果存在旧值，返回旧值
                                match old_value {
                                    Some(old) => CommandResponse::ok(vec![old]),
                                    None => CommandResponse::ok_empty(),
                                }
                            }
                            Err(e) => e.into(),
                        }
                    }
                    None => KvError::invalid_command("HSET 命令缺少值").into(),
                }
            }
            None => KvError::invalid_command("HSET 命令缺少键值对").into(),
        }
    }
}

// ==================== HEXIST 命令 ====================

/// HEXIST 命令实现
///
/// 检查指定的哈希表中是否存在某个键
#[async_trait]
impl CommandService for Hexist {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        match store.contains(&self.table, &self.key).await {
            Ok(exists) => {
                // 返回布尔值表死是否存在
                let value = Value::bool(exists);
                CommandResponse::ok(vec![value])
            }
            Err(e) => e.into(),
        }
    }
}

// ==================== HGETALL 命令 ====================

/// HGETALL 命令实现
///
/// 获取指定哈希表中的所有键值对
#[async_trait]
impl CommandService for Hgetall {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        match store.get_all(&self.table).await {
            Ok(pairs) => CommandResponse::ok_with_pairs(pairs),
            Err(e) => e.into(),
        }
    }
}

// ==================== HDEL 命令 ====================

/// HDEL 命令实现
///
/// 从指定的哈希表中删除一个键
#[async_trait]
impl CommandService for Hdel {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        match store.del(&self.table, &self.key).await {
            Ok(Some(value)) => CommandResponse::ok(vec![value]),
            Ok(None) => KvError::not_found(&self.table, &self.key).into(),
            Err(e) => e.into(),
        }
    }
}

// ==================== 批量命令实现 ====================

/// HMGET 命令实现
///
/// 批量获取多个键的值
#[async_trait]
impl CommandService for Hmget {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        if self.keys.is_empty() {
            return KvError::invalid_command("HMGET 命令需要至少一个键").into();
        }

        let keys: Vec<&str> = self.keys.iter().map(|s| s.as_str()).collect();

        match store.mget(&self.table, &keys).await {
            Ok(values) => {
                // 只返回存在的值，过滤掉 None
                // let existing_values: Vec<Value> = values.into_iter().filter_map(|v| v).collect();
                let existing_values: Vec<Value> = values.into_iter().flatten().collect();
                CommandResponse::ok(existing_values)
            }
            Err(e) => e.into(),
        }
    }
}

/// HMSET 命令实现
///
/// 批量设置多个键值对
#[async_trait]
impl CommandService for Hmset {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        if self.pairs.is_empty() {
            return KvError::invalid_command("HMSET 命令需要至少一个键值对").into();
        }

        // 转换为存储层需要的格式
        let mut storage_pairs = Vec::new();

        for pair in self.pairs {
            match pair.value {
                Some(value) => storage_pairs.push((pair.key, value)),
                None => {
                    return KvError::invalid_command(format!("键 '{}' 缺少值", pair.key)).into();
                }
            }
        }

        match store.mset(&self.table, storage_pairs).await {
            Ok(()) => CommandResponse::ok_empty(),
            Err(e) => e.into(),
        }
    }
}

/// HMDEL 命令实现
///
/// 批量删除多个键
#[async_trait]
impl CommandService for Hmdel {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        if self.keys.is_empty() {
            return KvError::invalid_command("HMDel 命令需要至少一个键").into();
        }

        let keys: Vec<&str> = self.keys.iter().map(|s| s.as_str()).collect();

        match store.mdel(&self.table, &keys).await {
            Ok(deleted_values) => {
                // 只返回实际被删除的值
                let existing_values: Vec<Value> = deleted_values.into_iter().flatten().collect();
                CommandResponse::ok(existing_values)
            }
            Err(e) => e.into(),
        }
    }
}

/// HMEXIST 命令实现
///
/// 批量检查多个键是否存在
#[async_trait]
impl CommandService for Hmexist {
    async fn execute(self, store: &dyn Storage) -> CommandResponse {
        if self.keys.is_empty() {
            return KvError::invalid_command("HMEXIST 命令需要至少一个键").into();
        }

        let keys: Vec<&str> = self.keys.iter().map(|s| s.as_str()).collect();

        match store.mexist(&self.table, &keys).await {
            Ok(exists_flags) => {
                // 将布尔值转换为 Value
                let values: Vec<Value> = exists_flags.into_iter().map(Value::bool).collect();
                CommandResponse::ok(values)
            }
            Err(e) => e.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemDb, Value};

    /// 创建测试用的存储实例
    fn create_test_storage() -> MemDb {
        MemDb::new()
    }

    // ==================== HGET 测试 ====================

    #[tokio::test]
    async fn test_hget_existing_key() {
        let storage = create_test_storage();
        let table = "users";
        let key = "alice";
        let value = Value::string("Alice Smith");

        // 先设置一个值
        storage
            .set(table, key.to_string(), value.clone())
            .await
            .unwrap();

        // 测试 HGET
        let cmd = Hget {
            table: table.to_string(),
            key: key.to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.values.len(), 1);
        assert_eq!(response.values[0].type_name(), "string");
    }

    #[tokio::test]
    async fn test_hget_nonexistent_key() {
        let storage = create_test_storage();

        let cmd = Hget {
            table: "users".to_string(),
            key: "nonexistent".to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 404);
        assert!(response.message.contains("nonexistent"));
        assert!(response.values.is_empty());
    }

    // ==================== HSET 测试 ====================

    #[tokio::test]
    async fn test_hset_new_key() {
        let storage = create_test_storage();

        let cmd = Hset {
            table: "users".to_string(),
            pair: Some(Kvpair::new("bob", Value::string("Bob Jones"))),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        // 新键应该返回空响应
        assert!(response.values.is_empty());

        // 验证值确实被设置了
        let stored_value = storage.get("users", "bob").await.unwrap();
        assert!(stored_value.is_some());
    }

    #[tokio::test]
    async fn test_hset_existing_key() {
        let storage = create_test_storage();
        let table = "users";
        let key = "charlie";

        // 先设置一个值
        let old_value = Value::string("Charlie Old");
        storage
            .set(table, key.to_string(), old_value.clone())
            .await
            .unwrap();

        // 更新值
        let cmd = Hset {
            table: table.to_string(),
            pair: Some(Kvpair::new(key, Value::string("Charlie New"))),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        // 应该返回旧值
        assert_eq!(response.values.len(), 1);
        assert_eq!(response.values[0].type_name(), "string");
    }

    #[tokio::test]
    async fn test_hset_missing_pair() {
        let storage = create_test_storage();

        let cmd = Hset {
            table: "users".to_string(),
            pair: None,
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 400);
        assert!(response.message.contains("缺少键值对"));
    }

    #[tokio::test]
    async fn test_hset_missing_value() {
        let storage = create_test_storage();

        let cmd = Hset {
            table: "users".to_string(),
            pair: Some(Kvpair {
                key: "test".to_string(),
                value: None,
            }),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 400);
        assert!(response.message.contains("缺少值"));
    }

    // ==================== HEXIST 测试 ====================

    #[tokio::test]
    async fn test_hexist_existing_key() {
        let storage = create_test_storage();
        let table = "users";
        let key = "david";

        // 先设置一个值
        storage
            .set(table, key.to_string(), Value::string("David"))
            .await
            .unwrap();

        let cmd = Hexist {
            table: table.to_string(),
            key: key.to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.values.len(), 1);

        // 检查返回的是布尔值 true
        if let Some(value::Value::Bool(exists)) = &response.values[0].value {
            assert!(*exists);
        } else {
            panic!("期望返回布尔值");
        }
    }

    #[tokio::test]
    async fn test_hexist_nonexistent_key() {
        let storage = create_test_storage();

        let cmd = Hexist {
            table: "users".to_string(),
            key: "nonexistent".to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.values.len(), 1);

        // 检查返回的是布尔值 false
        if let Some(value::Value::Bool(exists)) = &response.values[0].value {
            assert!(!*exists);
        } else {
            panic!("期望返回布尔值");
        }
    }

    // ==================== HGETALL 测试 ====================

    #[tokio::test]
    async fn test_hgetall_with_data() {
        let storage = create_test_storage();
        let table = "products";

        // 设置多个键值对
        let pairs = vec![
            ("laptop".to_string(), Value::string("联想笔记本")),
            ("mouse".to_string(), Value::string("罗技鼠标")),
            ("keyboard".to_string(), Value::string("机械键盘")),
        ];

        storage.mset(table, pairs).await.unwrap();

        let cmd = Hgetall {
            table: table.to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.pairs.len(), 3);
        assert!(response.values.is_empty()); // HGETALL 返回 pairs 而不是 values

        // 检查所有键都存在
        let keys: Vec<String> = response.pairs.iter().map(|p| p.key.clone()).collect();
        assert!(keys.contains(&"laptop".to_string()));
        assert!(keys.contains(&"mouse".to_string()));
        assert!(keys.contains(&"keyboard".to_string()));
    }

    #[tokio::test]
    async fn test_hgetall_empty_table() {
        let storage = create_test_storage();

        let cmd = Hgetall {
            table: "empty_table".to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 404);
        assert!(response.message.contains("不存在"));
    }

    // ==================== HDEL 测试 ====================

    #[tokio::test]
    async fn test_hdel_existing_key() {
        let storage = create_test_storage();
        let table = "users";
        let key = "eve";
        let value = Value::string("Eve");

        // 先设置一个值
        storage.set(table, key.to_string(), value).await.unwrap();

        let cmd = Hdel {
            table: table.to_string(),
            key: key.to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.values.len(), 1);

        // 验证键确实被删除了
        let after_delete = storage.get(table, key).await.unwrap();
        assert!(after_delete.is_none());
    }

    #[tokio::test]
    async fn test_hdel_nonexistent_key() {
        let storage = create_test_storage();

        let cmd = Hdel {
            table: "users".to_string(),
            key: "nonexistent".to_string(),
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 404);
        assert!(response.message.contains("nonexistent"));
    }

    // ==================== 批量命令测试 ====================

    #[tokio::test]
    async fn test_hmget() {
        let storage = create_test_storage();
        let table = "test";

        // 设置一些数据
        storage
            .mset(
                table,
                vec![
                    ("key1".to_string(), Value::string("value1")),
                    ("key2".to_string(), Value::string("value2")),
                ],
            )
            .await
            .unwrap();

        let cmd = Hmget {
            table: table.to_string(),
            keys: vec!["key1".to_string(), "key2".to_string(), "key3".to_string()],
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        // 只返回存在的值，所以应该是 2 个而不是 3 个
        assert_eq!(response.values.len(), 2);
    }

    #[tokio::test]
    async fn test_hmset() {
        let storage = create_test_storage();

        let cmd = Hmset {
            table: "batch_test".to_string(),
            pairs: vec![
                Kvpair::new("k1", Value::string("v1")),
                Kvpair::new("k2", Value::integer(42)),
                Kvpair::new("k3", Value::bool(true)),
            ],
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);

        // 验证所有值都被设置了
        let stored = storage
            .mget("batch_test", &["k1", "k2", "k3"])
            .await
            .unwrap();
        assert_eq!(stored.len(), 3);
        assert!(stored[0].is_some());
        assert!(stored[1].is_some());
        assert!(stored[2].is_some());
    }

    #[tokio::test]
    async fn test_hmexist() {
        let storage = create_test_storage();
        let table = "exist_test";

        // 设置一些数据
        storage
            .set(table, "exists".to_string(), Value::string("value"))
            .await
            .unwrap();

        let cmd = Hmexist {
            table: table.to_string(),
            keys: vec!["exists".to_string(), "not_exists".to_string()],
        };

        let response = cmd.execute(&storage).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.values.len(), 2);

        // 检查返回的布尔值
        if let Some(value::Value::Bool(first_exists)) = &response.values[0].value {
            assert!(*first_exists);
        }
        if let Some(value::Value::Bool(second_exists)) = &response.values[1].value {
            assert!(!*second_exists);
        }
    }

    #[tokio::test]
    async fn test_empty_batch_commands() {
        let storage = create_test_storage();

        // 测试空的批量命令
        let empty_hmget = Hmget {
            table: "test".to_string(),
            keys: vec![],
        };
        let response = empty_hmget.execute(&storage).await;
        assert_eq!(response.status, 400);

        let empty_hmset = Hmset {
            table: "test".to_string(),
            pairs: vec![],
        };
        let response = empty_hmset.execute(&storage).await;
        assert_eq!(response.status, 400);
    }
}
