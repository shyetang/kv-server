//! 内存存储实现
//!
//! 提供了一个基于 HashMap 的内存存储实现，适合用于开发、测试和小规模部署。

use crate::storage::Storage;
use crate::{KvError, Kvpair, Result, Value};
use async_trait::async_trait;
use futures::Stream;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
/// 内存存储实现
///
/// MemDb 使用 HashMap 在内存中存储数据，支持多线程并发访问。
/// 数据不会持久化，服务重启后会丢失所有数据。
///
/// # 特性
/// - 线程安全：使用 RwLock 保证并发安全
/// - 高性能：所有操作都在内存中进行
/// - 简单易用：无需配置，开箱即用
///
/// # 适用场景
/// - 开发和测试环境
/// - 缓存服务
/// - 小规模部署（数据量不大且不需要持久化）
#[derive(Debug, Clone)]
pub struct MemDb {
    /// 存储所有表的数据
    /// 外层 HashMap: table_name -> table_data
    /// 内层 HashMap: key -> value
    tables: Arc<RwLock<HashMap<String, HashMap<String, Value>>>>,
}

impl MemDb {
    /// 创建一个新的内存存储实例
    ///
    /// # 示例
    /// ```rust
    /// use kv_server::storage::MemDb;
    ///
    /// let db = MemDb::new();
    /// ```
    pub fn new() -> Self {
        Self {
            tables: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建一个带有初始数据的内存存储实例（主要用于测试）
    ///
    /// # 参数
    /// * `initial_data` - 初始数据，格式为 table_name -> (key -> value)
    pub fn with_data(initial_data: HashMap<String, HashMap<String, Value>>) -> Self {
        Self {
            tables: Arc::new(RwLock::new(initial_data)),
        }
    }

    /// 获取存储的统计信息
    ///
    /// # 返回
    /// * `(表数量, 总键值对数量)`
    pub async fn stats(&self) -> (usize, usize) {
        let tables = self.tables.read().await;
        let table_count = tables.len();
        let total_pairs = tables.values().map(|table| table.len()).sum();
        (table_count, total_pairs)
    }
}

impl Default for MemDb {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Storage for MemDb {
    async fn get(&self, table: &str, key: &str) -> crate::Result<Option<Value>> {
        let tables = self.tables.read().await;
        match tables.get(table) {
            Some(table_data) => Ok(table_data.get(key).cloned()),
            None => Ok(None), // 表不存在时返回 None 而不是错误
        }
    }

    async fn set(&self, table: &str, key: String, value: Value) -> Result<Option<Value>> {
        let mut tables = self.tables.write().await;
        // 如果表不存在，创建一个新的表
        let table_data = tables.entry(table.to_string()).or_insert_with(HashMap::new);
        // 插入或更新值，返回旧值
        Ok(table_data.insert(key, value))
    }

    async fn contains(&self, table: &str, key: &str) -> crate::Result<bool> {
        let tables = self.tables.read().await;

        match tables.get(table) {
            Some(table_data) => Ok(table_data.contains_key(key)),
            None => Ok(false), // 表不存在时返回 false 而不是错误
        }
    }

    async fn del(&self, table: &str, key: &str) -> crate::Result<Option<Value>> {
        let mut tables = self.tables.write().await;

        match tables.get_mut(table) {
            Some(table_data) => Ok(table_data.remove(key)),
            None => Ok(None), // 表不存在时返回 None 而不是错误
        }
    }

    async fn get_all(&self, table: &str) -> crate::Result<Vec<Kvpair>> {
        let tables = self.tables.read().await;

        match tables.get(table) {
            Some(table_data) => {
                let pairs = table_data
                    .iter()
                    .map(|(key, value)| Kvpair {
                        key: key.clone(),
                        value: Some(value.clone()),
                    })
                    .collect();
                Ok(pairs)
            }
            None => Err(KvError::table_not_found(table)),
        }
    }

    async fn scan(
        &self,
        table: &str,
    ) -> Result<Box<dyn Stream<Item = crate::Result<Kvpair>> + Send + Unpin>> {
        let pairs = self.get_all(table).await?;

        let stream = futures::stream::iter(pairs.into_iter().map(Ok));

        Ok(Box::new(stream))
    }

    async fn mget(&self, table: &str, keys: &[&str]) -> crate::Result<Vec<Option<Value>>> {
        let tables = self.tables.read().await;

        match tables.get(table) {
            Some(table_data) => {
                let values = keys
                    .iter()
                    .map(|key| table_data.get(*key).cloned())
                    .collect();
                Ok(values)
            }
            None => {
                // 表不存在时,所有键都返回 None
                Ok(vec![None; keys.len()])
            }
        }
    }

    async fn mset(&self, table: &str, pair: Vec<(String, Value)>) -> crate::Result<()> {
        let mut tables = self.tables.write().await;

        // 如果表不存在，创建一个新的表
        let table_data = tables.entry(table.to_string()).or_insert_with(HashMap::new);

        // 批量插入所有键值对
        for (key, value) in pair {
            table_data.insert(key, value);
        }

        Ok(())
    }

    async fn mdel(&self, table: &str, keys: &[&str]) -> crate::Result<Vec<Option<Value>>> {
        let mut tables = self.tables.write().await;

        match tables.get_mut(table) {
            Some(table_data) => {
                let values = keys.iter().map(|key| table_data.remove(*key)).collect();
                Ok(values)
            }
            None => {
                // 表不存在时，所有键都返回 None
                Ok(vec![None; keys.len()])
            }
        }
    }

    async fn mexist(&self, table: &str, keys: &[&str]) -> crate::Result<Vec<bool>> {
        let tables = self.tables.read().await;

        match tables.get(table) {
            Some(table_data) => {
                let exists = keys
                    .iter()
                    .map(|key| table_data.contains_key(*key))
                    .collect();
                Ok(exists)
            }
            None => {
                // 表不存在时，所有键都返回 false
                Ok(vec![false; keys.len()])
            }
        }
    }

    async fn len(&self, table: &str) -> crate::Result<usize> {
        let tables = self.tables.read().await;

        match tables.get(table) {
            Some(table_data) => Ok(table_data.len()),
            None => Err(KvError::table_not_found(table)),
        }
    }

    async fn clear(&self, table: &str) -> crate::Result<()> {
        let mut tables = self.tables.write().await;

        match tables.get_mut(table) {
            Some(table_data) => {
                table_data.clear();
                Ok(())
            }
            None => Err(KvError::table_not_found(table)), // 表不存在时返回错误
        }
    }

    async fn drop_table(&self, table: &str) -> crate::Result<bool> {
        let mut tables = self.tables.write().await;
        Ok(tables.remove(table).is_some())
    }

    async fn list_tables(&self) -> crate::Result<Vec<String>> {
        let tables = self.tables.read().await;
        Ok(tables.keys().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pb::abi::Value;
    use crate::storage::tests::{test_storage_basic_operations, test_storage_batch_operations};
    use futures::StreamExt;

    #[tokio::test]
    async fn test_memdb_new() {
        let db = MemDb::new();
        let (table_count, pair_count) = db.stats().await;
        assert_eq!(table_count, 0);
        assert_eq!(pair_count, 0);
    }

    #[tokio::test]
    async fn test_memdb_basic_operations() {
        let db = MemDb::new();
        test_storage_basic_operations(db).await;
    }

    #[tokio::test]
    async fn test_memdb_batch_operations() {
        let db = MemDb::new();
        test_storage_batch_operations(db).await;
    }

    #[tokio::test]
    async fn test_memdb_get_nonexistent_table() {
        let db = MemDb::new();
        let result = db.get("nonexistent", "key").await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_memdb_set_creates_table() {
        let db = MemDb::new();
        let table = "new_table";
        let key = "key1";
        let value = Value::string("value1");

        db.set(table, key.to_string(), value).await.unwrap();

        let tables = db.list_tables().await.unwrap();
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0], table);

        let retrieved = db.get(table, key).await.unwrap();
        assert!(retrieved.is_some());
    }

    #[tokio::test]
    async fn test_memdb_get_all() {
        let db = MemDb::new();
        let table = "test_table";

        // 设置一些数据
        let pairs = vec![
            ("key1".to_string(), Value::string("value1")),
            ("key2".to_string(), Value::integer(42)),
            ("key3".to_string(), Value::bool(true)),
        ];

        db.mset(table, pairs).await.unwrap();

        // 获取所有数据
        let all_pairs = db.get_all(table).await.unwrap();
        assert_eq!(all_pairs.len(), 3);

        // 检查所有键都存在
        let keys: Vec<String> = all_pairs.iter().map(|p| p.key.clone()).collect();
        assert!(keys.contains(&"key1".to_string()));
        assert!(keys.contains(&"key2".to_string()));
        assert!(keys.contains(&"key3".to_string()));
    }

    #[tokio::test]
    async fn test_memdb_get_all_nonexistent_table() {
        let db = MemDb::new();
        let result = db.get_all("nonexistent").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), KvError::TableNotFound { .. }));
    }

    #[tokio::test]
    async fn test_memdb_scan() {
        let db = MemDb::new();
        let table = "scan_table";

        // 设置测试数据
        let pairs = vec![
            ("key1".to_string(), Value::string("value1")),
            ("key2".to_string(), Value::string("value2")),
        ];

        db.mset(table, pairs).await.unwrap();

        // 测试扫描
        let mut stream = db.scan(table).await.unwrap();
        let mut count = 0;
        let mut keys = Vec::new();

        while let Some(result) = stream.next().await {
            let pair = result.unwrap();
            keys.push(pair.key);
            count += 1;
        }

        assert_eq!(count, 2);
        assert!(keys.contains(&"key1".to_string()));
        assert!(keys.contains(&"key2".to_string()));
    }

    #[tokio::test]
    async fn test_memdb_len_and_empty() {
        let db = MemDb::new();
        let table = "len_test";

        // 空表的长度检查应该返回错误
        let result = db.len(table).await;
        assert!(result.is_err());

        // 设置数据后再检查
        db.set(table, "key1".to_string(), Value::string("value1"))
            .await
            .unwrap();

        let len = db.len(table).await.unwrap();
        assert_eq!(len, 1);

        let is_empty = db.is_empty(table).await.unwrap();
        assert!(!is_empty);

        // 清空表
        db.clear(table).await.unwrap();

        let len = db.len(table).await.unwrap();
        assert_eq!(len, 0);

        let is_empty = db.is_empty(table).await.unwrap();
        assert!(is_empty);
    }

    #[tokio::test]
    async fn test_memdb_drop_table() {
        let db = MemDb::new();
        let table = "drop_test";

        // 尝试删除不存在的表
        let result = db.drop_table(table).await.unwrap();
        assert!(!result);

        // 创建表并添加数据
        db.set(table, "key1".to_string(), Value::string("value1"))
            .await
            .unwrap();

        // 确认表存在
        let tables = db.list_tables().await.unwrap();
        assert_eq!(tables.len(), 1);

        // 删除表
        let result = db.drop_table(table).await.unwrap();
        assert!(result);

        // 确认表不存在
        let tables = db.list_tables().await.unwrap();
        assert_eq!(tables.len(), 0);
    }

    #[tokio::test]
    async fn test_memdb_with_initial_data() {
        let mut initial_data = HashMap::new();
        let mut table_data = HashMap::new();
        table_data.insert("key1".to_string(), Value::string("value1"));
        table_data.insert("key2".to_string(), Value::integer(42));
        initial_data.insert("test_table".to_string(), table_data);

        let db = MemDb::with_data(initial_data);

        let value1 = db.get("test_table", "key1").await.unwrap();
        assert!(value1.is_some());

        let value2 = db.get("test_table", "key2").await.unwrap();
        assert!(value2.is_some());

        let (table_count, pair_count) = db.stats().await;
        assert_eq!(table_count, 1);
        assert_eq!(pair_count, 2);
    }

    #[tokio::test]
    async fn test_memdb_concurrent_access() {
        use std::sync::Arc;
        use tokio::task;

        let db = Arc::new(MemDb::new());
        let table = "concurrent_test";

        // 启动多个并发任务
        let mut handles = Vec::new();

        for i in 0..10 {
            let db_clone = Arc::clone(&db);
            let handle = task::spawn(async move {
                let key = format!("key{i}");
                let value = Value::integer(i);
                db_clone.set(table, key, value).await.unwrap();
            });
            handles.push(handle);
        }

        // 等待所有任务完成
        for handle in handles {
            handle.await.unwrap();
        }

        // 验证所有数据都正确写入
        let len = db.len(table).await.unwrap();
        assert_eq!(len, 10);

        for i in 0..10 {
            let key = format!("key{i}");
            let value = db.get(table, &key).await.unwrap();
            assert!(value.is_some());
        }
    }
}
