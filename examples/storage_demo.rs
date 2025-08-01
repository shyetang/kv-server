//! 存储系统使用演示
//!
//! 展示如何使用 KV Server 的存储抽象和 MemDB 实现

use futures::StreamExt;
use kv_server::{MemDb, Storage, Value};
use std::time::Instant;

/// 基本存储操作演示
async fn demonstrate_basic_operations() {
    println!(" 基本存储操作演示\n");

    let storage = MemDb::new();
    let table = "users";

    println!("1. 设置用户数据:");
    // 设置一些用户数据
    let users = vec![
        ("alice", Value::string("Alice Smith, age: 25")),
        ("bob", Value::string("Bob Jones, age: 30")),
        ("charlie", Value::string("Charlie Brown, age: 28")),
    ];

    for (key, value) in users {
        let old_value = storage.set(table, key.to_string(), value).await.unwrap();
        println!(
            "   设置用户 {}: {}",
            key,
            if old_value.is_some() {
                "更新"
            } else {
                "新建"
            }
        );
    }

    println!("\n2. 获取用户数据:");
    let alice = storage.get(table, "alice").await.unwrap();
    match alice {
        Some(value) => println!("   👤 Alice: {:?}", value),
        None => println!("   Alice 不存在"),
    }

    println!("\n3. 检查用户存在性:");
    let users_to_check = vec!["alice", "bob", "david"];
    for user in users_to_check {
        let exists = storage.contains(table, user).await.unwrap();
        println!(
            "   {} {}: {}",
            if exists { "✅" } else { "❌" },
            user,
            if exists { "存在" } else { "不存在" }
        );
    }

    println!("\n4. 获取所有用户:");
    let all_users = storage.get_all(table).await.unwrap();
    println!("   总用户数: {}", all_users.len());
    for user in all_users {
        println!(
            "   {}: {:?}",
            user.key,
            user.value.unwrap_or_else(|| Value::string("无数据"))
        );
    }

    println!("\n5. 删除用户:");
    let deleted = storage.del(table, "bob").await.unwrap();
    match deleted {
        Some(value) => println!("   🗑️  删除了 Bob: {:?}", value),
        None => println!("   Bob 不存在"),
    }

    // 检查删除后的状态
    let len = storage.len(table).await.unwrap();
    println!("   删除后剩余用户数: {}", len);
}

/// 批量操作演示
async fn demonstrate_batch_operations() {
    println!("\n批量操作演示\n");

    let storage = MemDb::new();
    let table = "products";

    println!("1. 批量设置产品数据:");
    let products = vec![
        ("laptop".to_string(), Value::string("联想 ThinkPad")),
        ("mouse".to_string(), Value::string("罗技 MX Master")),
        ("keyboard".to_string(), Value::string("机械键盘")),
        ("monitor".to_string(), Value::string("4K 显示器")),
        ("headphones".to_string(), Value::string("降噪耳机")),
    ];

    let start = Instant::now();
    storage.mset(table, products).await.unwrap();
    let duration = start.elapsed();
    println!("   批量设置 5 个产品，耗时: {:?}", duration);

    println!("\n2. 批量获取产品数据:");
    let keys_to_get = vec!["laptop", "mouse", "tablet", "keyboard"];
    let values = storage.mget(table, &keys_to_get).await.unwrap();

    for (key, value) in keys_to_get.iter().zip(values.iter()) {
        match value {
            Some(v) => println!("   📦 {}: {:?}", key, v),
            None => println!("   {}: 不存在", key),
        }
    }

    println!("\n3. 批量检查存在性:");
    let keys_to_check = vec!["laptop", "tablet", "mouse", "phone"];
    let exists = storage.mexist(table, &keys_to_check).await.unwrap();

    for (key, exists) in keys_to_check.iter().zip(exists.iter()) {
        println!(
            "   {} {}: {}",
            if *exists { "✅" } else { "❌" },
            key,
            if *exists { "存在" } else { "不存在" }
        );
    }

    println!("\n4. 批量删除产品:");
    let keys_to_delete = vec!["mouse", "keyboard"];
    let deleted_values = storage.mdel(table, &keys_to_delete).await.unwrap();

    for (key, deleted) in keys_to_delete.iter().zip(deleted_values.iter()) {
        match deleted {
            Some(v) => println!("   🗑️  删除了 {}: {:?}", key, v),
            None => println!("   ❌ {}: 不存在", key),
        }
    }

    let remaining = storage.len(table).await.unwrap();
    println!("   删除后剩余产品数: {}", remaining);
}

/// 流式处理演示
async fn demonstrate_streaming() {
    println!("\n流式处理演示\n");

    let storage = MemDb::new();
    let table = "logs";

    // 创建大量日志数据
    println!("1. 创建日志数据:");
    let mut log_entries = Vec::new();
    for i in 1..=20 {
        let key = format!("log_{:03}", i);
        let value = Value::string(format!("日志条目 {} - 时间戳: {}", i, i * 1000));
        log_entries.push((key, value));
    }

    storage.mset(table, log_entries).await.unwrap();
    println!("   创建了 20 条日志记录");

    println!("\n2. 流式读取日志:");
    let mut stream = storage.scan(table).await.unwrap();
    let mut count = 0;

    while let Some(result) = stream.next().await {
        match result {
            Ok(pair) => {
                count += 1;
                if count <= 5 {
                    // 只显示前5条
                    println!(
                        "   📝 {}: {:?}",
                        pair.key,
                        pair.value.unwrap_or_else(|| Value::string("无数据"))
                    );
                }
            }
            Err(e) => {
                println!("   读取错误: {}", e);
                break;
            }
        }
    }

    println!("   总共读取了 {} 条日志记录", count);
}

/// 表管理演示
async fn demonstrate_table_management() {
    println!("\n 表管理演示\n");

    let storage = MemDb::new();

    println!("1. 创建多个表:");
    let tables = vec!["users", "products", "orders", "logs"];
    for table in &tables {
        storage
            .set(table, "dummy".to_string(), Value::string("占位数据"))
            .await
            .unwrap();
        println!("   创建表: {}", table);
    }

    println!("\n2. 列出所有表:");
    let all_tables = storage.list_tables().await.unwrap();
    println!("   当前表数量: {}", all_tables.len());
    for table in &all_tables {
        let len = storage.len(table).await.unwrap();
        println!("   表 {}: {} 个键值对", table, len);
    }

    println!("\n3. 清空表:");
    let table_to_clear = "products";
    // 先添加一些数据
    storage
        .mset(
            table_to_clear,
            vec![
                ("item1".to_string(), Value::string("产品1")),
                ("item2".to_string(), Value::string("产品2")),
            ],
        )
        .await
        .unwrap();

    let before_clear = storage.len(table_to_clear).await.unwrap();
    println!(
        "   清空前 {} 表有 {} 个键值对",
        table_to_clear, before_clear
    );

    storage.clear(table_to_clear).await.unwrap();
    let after_clear = storage.len(table_to_clear).await.unwrap();
    println!(
        "   清空后 {} 表有 {} 个键值对",
        table_to_clear, after_clear
    );

    println!("\n4. 删除表:");
    let table_to_drop = "logs";
    let dropped = storage.drop_table(table_to_drop).await.unwrap();
    println!(
        "   {} 删除表 {}: {}",
        if dropped { "✅" } else { "❌" },
        table_to_drop,
        if dropped { "成功" } else { "不存在" }
    );

    let final_tables = storage.list_tables().await.unwrap();
    println!("   最终表数量: {}", final_tables.len());
}

/// 性能测试演示
async fn demonstrate_performance() {
    println!("\n⚡ 性能测试演示\n");

    let storage = MemDb::new();
    let table = "performance_test";

    println!("1. 写入性能测试:");
    let start = Instant::now();

    // 单个写入性能测试
    for i in 0..1000 {
        let key = format!("key_{}", i);
        let value = Value::integer(i);
        storage.set(table, key, value).await.unwrap();
    }

    let single_write_duration = start.elapsed();
    println!(
        "   单个写入 1000 条记录耗时: {:?}",
        single_write_duration
    );

    // 批量写入性能测试
    let batch_table = "batch_performance";
    let mut batch_data = Vec::new();
    for i in 0..1000 {
        let key = format!("batch_key_{}", i);
        let value = Value::integer(i);
        batch_data.push((key, value));
    }

    let start = Instant::now();
    storage.mset(batch_table, batch_data).await.unwrap();
    let batch_write_duration = start.elapsed();
    println!("   批量写入 1000 条记录耗时: {:?}", batch_write_duration);

    let improvement =
        single_write_duration.as_nanos() as f64 / batch_write_duration.as_nanos() as f64;
    println!("   批量写入性能提升: {:.2}x", improvement);

    println!("\n2. 读取性能测试:");
    let start = Instant::now();

    for i in 0..1000 {
        let key = format!("key_{}", i);
        storage.get(table, &key).await.unwrap();
    }

    let read_duration = start.elapsed();
    println!("   读取 1000 条记录耗时: {:?}", read_duration);

    println!("\n3. 存储统计:");
    let (table_count, total_pairs) = storage.stats().await;
    println!("   总表数: {}", table_count);
    println!("   总键值对数: {}", total_pairs);
}

#[tokio::main]
async fn main() {
    println!("KV Server 存储系统演示");
    println!("=====================================\n");

    demonstrate_basic_operations().await;
    demonstrate_batch_operations().await;
    demonstrate_streaming().await;
    demonstrate_table_management().await;
    demonstrate_performance().await;

    println!("\n存储系统演示完成！");
    println!("\n总结:");
    println!("   - 支持基本的 CRUD 操作");
    println!("   - 高效的批量操作");
    println!("   - 流式数据处理");
    println!("   - 完整的表管理功能");
    println!("   - 优异的内存性能");
    println!("   - 线程安全的并发访问");
    println!("   - 简单易用的 API");
}
