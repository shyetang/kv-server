//! 存储抽象层
//!
//! 定义了存储的基本接口和实现，支持不同的存储后端

use crate::{Kvpair, Result, Value};
use async_trait::async_trait;

pub mod memory;

pub use memory::MemDb;

/// 存储抽象 trait
///
/// 定义了 KV 存储的基本操作接口，所有存储实现都必须实现此 trait。
/// 这样可以轻松地在不同存储后端之间切换，而无需修改上层业务逻辑。
#[async_trait]
pub trait Storage: Send + Sync + 'static {
    /// 从指定的 HashTable 中获取一个 key 的 value
    ///
    /// # 参数
    /// * `table` - 表名
    /// * `key` - 键名
    ///
    /// # 返回
    /// * `Ok(Some(Value))` - 找到了对应的值
    /// * `Ok(None)` - 键不存在
    /// * `Err(KvError)` - 发生错误
    async fn get(&self, table: &str, key: &str) -> Result<Option<Value>>;

    /// 在指定的 HashTable 中设置一个 key 的 value
    ///
    /// # 参数
    /// * `table` - 表名，如果不存在会自动创建
    /// * `key` - 键名
    /// * `value` - 要设置的值
    ///
    /// # 返回
    /// * `Ok(Some(Value))` - 返回被替换的旧值
    /// * `Ok(None)` - 该键之前不存在
    /// * `Err(KvError)` - 发生错误
    async fn set(&self, table: &str, key: String, value: Value) -> Result<Option<Value>>;

    /// 检查指定的 HashTable 中是否包含某个 key
    ///
    /// # 参数
    /// * `table` - 表名
    /// * `key` - 键名
    ///
    /// # 返回
    /// * `Ok(true)` - 键存在
    /// * `Ok(false)` - 键不存在或表不存在
    /// * `Err(KvError)` - 发生错误
    async fn contains(&self, table: &str, key: &str) -> Result<bool>;

    /// 从指定的 HashTable 中删除一个 key
    ///
    /// # 参数
    /// * `table` - 表名
    /// * `key` - 键名
    ///
    /// # 返回
    /// * `Ok(Some(Value))` - 返回被删除的值
    /// * `Ok(None)` - 键不存在
    /// * `Err(KvError)` - 发生错误
    async fn del(&self, table: &str, key: &str) -> Result<Option<Value>>;

    /// 获取指定 HashTable 中的所有键值对
    ///
    /// # 参数
    /// * `table` - 表名
    ///
    /// # 返回
    /// * `Ok(Vec<Kvpair>)` - 所有键值对的列表
    /// * `Err(KvError)` - 发生错误（如表不存在）
    ///
    /// # 注意
    /// 此方法会将所有数据加载到内存中，对于大型数据集可能会消耗大量内存。
    /// 建议在生产环境中谨慎使用，或考虑使用 `scan` 方法进行流式处理。
    async fn get_all(&self, table: &str) -> Result<Vec<Kvpair>>;

    /// 扫描指定 HashTable 中的所有键值对（流式处理）
    ///
    /// # 参数
    /// * `table` - 表名
    ///
    /// # 返回
    /// * `Ok(impl Stream<Item = Result<Kvpair>>)` - 键值对流
    /// * `Err(KvError)` - 发生错误
    ///
    /// # 优点
    /// 相比 `get_all`，此方法适合处理大型数据集，因为它不会一次性加载所有数据到内存。
    async fn scan(
        &self,
        table: &str,
    ) -> Result<Box<dyn futures::Stream<Item = Result<Kvpair>> + Send + Unpin>>;

    /// 批量获取多个 key 的值
    ///
    /// # 参数
    /// * `table` - 表名
    /// * `keys` - 要获取的键名列表
    ///
    /// # 返回
    /// * `Ok(Vec<Option<Value>>)` - 按输入顺序返回的值列表，不存在的键对应 `None`
    /// * `Err(KvError)` - 发生错误
    async fn mget(&self, table: &str, keys: &[&str]) -> Result<Vec<Option<Value>>>;

    /// 批量设置多个键值对
    ///
    /// # 参数
    /// * `table` - 表名，如果不存在会自动创建
    /// * `pairs` - 要设置的键值对列表
    ///
    /// # 返回
    /// * `Ok(())` - 操作成功
    /// * `Err(KvError)` - 发生错误
    ///
    /// # 注意
    /// 这是一个原子操作，要么全部成功，要么全部失败。
    async fn mset(&self, table: &str, pair: Vec<(String, Value)>) -> Result<()>;

    /// 批量删除多个 key
    ///
    /// # 参数
    /// * `table` - 表名
    /// * `keys` - 要删除的键名列表
    ///
    /// # 返回
    /// * `Ok(Vec<Option<Value>>)` - 按输入顺序返回被删除的值列表，不存在的键对应 `None`
    /// * `Err(KvError)` - 发生错误
    async fn mdel(&self, table: &str, keys: &[&str]) -> Result<Vec<Option<Value>>>;

    /// 批量检查多个 key 是否存在
    ///
    /// # 参数
    /// * `table` - 表名
    /// * `keys` - 要检查的键名列表
    ///
    /// # 返回
    /// * `Ok(Vec<bool>)` - 按输入顺序返回的存在性检查结果
    /// * `Err(KvError)` - 发生错误
    async fn mexist(&self, table: &str, keys: &[&str]) -> Result<Vec<bool>>;

    /// 获取指定表中键值对的数量
    ///
    /// # 参数
    /// * `table` - 表名
    ///
    /// # 返回
    /// * `Ok(usize)` - 键值对数量
    /// * `Err(KvError)` - 发生错误（如表不存在）
    async fn len(&self, table: &str) -> Result<usize>;

    /// 检查指定表是否为空
    ///
    /// # 参数
    /// * `table` - 表名
    ///
    /// # 返回
    /// * `Ok(true)` - 表为空或不存在
    /// * `Ok(false)` - 表不为空
    /// * `Err(KvError)` - 发生错误
    async fn is_empty(&self, table: &str) -> Result<bool> {
        Ok(self.len(table).await? == 0)
    }

    /// 清空指定表的所有数据
    ///
    /// # 参数
    /// * `table` - 表名
    ///
    /// # 返回
    /// * `Ok(())` - 操作成功
    /// * `Err(KvError)` - 发生错误
    async fn clear(&self, table: &str) -> Result<()>;

    /// 删除整个表
    ///
    /// # 参数
    /// * `table` - 表名
    ///
    /// # 返回
    /// * `Ok(true)` - 表存在并被成功删除
    /// * `Ok(false)` - 表不存在
    /// * `Err(KvError)` - 发生错误
    async fn drop_table(&self, table: &str) -> Result<bool>;

    /// 列出所有表名
    ///
    /// # 返回
    /// * `Ok(Vec<String>)` - 所有表名的列表
    /// * `Err(KvError)` - 发生错误
    async fn list_tables(&self) -> Result<Vec<String>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pb::abi::Value;

    /// 通用的存储测试套件
    ///
    /// 这个函数可以用来测试任何实现了 Storage trait 的存储后端，
    /// 确保它们都遵循相同的行为约定。
    pub async fn test_storage_basic_operations<S: Storage>(storage: S) {
        let table = "test_table";
        let key = "test_key";
        let value = Value::string("test_value");

        // 测试基本的 set 和 get 操作
        let old_value = storage
            .set(table, key.to_string(), value.clone())
            .await
            .unwrap();
        assert!(old_value.is_none()); // 之前不存在

        let retrieved = storage.get(table, key).await.unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().type_name(), value.type_name());

        // 测试 contains 操作
        let exists = storage.contains(table, key).await.unwrap();
        assert!(exists);

        let not_exists = storage.contains(table, "nonexistent").await.unwrap();
        assert!(!not_exists);

        // 测试删除操作
        let deleted_value = storage.del(table, key).await.unwrap();
        assert!(deleted_value.is_some());

        let after_delete = storage.get(table, key).await.unwrap();
        assert!(after_delete.is_none());
    }

    /// 测试批量操作
    pub async fn test_storage_batch_operations<S: Storage>(storage: S) {
        let table = "batch_test";

        // 设置多个键值对
        let pairs = vec![
            ("key1".to_string(), Value::string("value1")),
            ("key2".to_string(), Value::integer(42)),
            ("key3".to_string(), Value::bool(true)),
        ];

        storage.mset(table, pairs).await.unwrap();

        // 批量获取
        let keys = vec!["key1", "key2", "key3", "nonexistent"];
        let values = storage.mget(table, &keys).await.unwrap();

        assert_eq!(values.len(), 4);
        assert!(values[0].is_some()); // key1
        assert!(values[1].is_some()); // key2
        assert!(values[2].is_some()); // key3
        assert!(values[3].is_none()); // nonexistent

        // 批量检查存在性
        let exists = storage.mexist(table, &keys).await.unwrap();
        assert_eq!(exists, vec![true, true, true, false]);

        // 批量删除
        let deleted = storage.mdel(table, &keys[0..2]).await.unwrap();
        assert_eq!(deleted.len(), 2);
        assert!(deleted[0].is_some());
        assert!(deleted[1].is_some());
    }
}
