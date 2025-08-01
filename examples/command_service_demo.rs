//! 命令服务系统演示
//!
//! 展示 KV Server 中所有支持的 HASH 操作命令的使用方法

use kv_server::{CommandRequest, Kvpair, MemDb, Value, dispatch};
use std::time::Instant;

/// 基本命令演示
async fn demonstrate_basic_commands() {
    println!("基本命令演示\n");

    let storage = MemDb::new();
    let table = "users";

    println!("1. HSET - 设置键值对:");

    // 设置一些用户数据
    let users = vec![
        ("alice", "Alice Smith - 软件工程师"),
        ("bob", "Bob Jones - 产品经理"),
        ("charlie", "Charlie Brown - 设计师"),
    ];

    for (key, desc) in users {
        let request = CommandRequest::new_hset(table, key, Value::string(desc));
        let response = dispatch(request, &storage).await;

        println!(
            "   {} 设置用户 {}: {}",
            if response.status == 200 { "✅" } else { "❌" },
            key,
            if response.status == 200 {
                "成功"
            } else {
                &response.message
            }
        );
    }

    println!("\n2. HGET - 获取单个键值:");

    let get_request = CommandRequest::new_hget(table, "alice");
    let get_response = dispatch(get_request, &storage).await;

    if get_response.status == 200 && !get_response.values.is_empty() {
        println!("   Alice: {:?}", get_response.values[0]);
    } else {
        println!("   获取 Alice 失败: {}", get_response.message);
    }

    println!("\n3. HEXIST - 检查键是否存在:");

    let users_to_check = vec!["alice", "bob", "david"];
    for user in users_to_check {
        let exist_request = CommandRequest::new_hexist(table, user);
        let exist_response = dispatch(exist_request, &storage).await;

        if exist_response.status == 200 && !exist_response.values.is_empty() {
            if let Some(kv_server::pb::abi::value::Value::Bool(exists)) =
                &exist_response.values[0].value
            {
                println!(
                    "   {} {}: {}",
                    if *exists { "✅" } else { "❌" },
                    user,
                    if *exists { "存在" } else { "不存在" }
                );
            }
        }
    }

    println!("\n4. HGETALL - 获取所有键值对:");

    let getall_request = CommandRequest::new_hgetall(table);
    let getall_response = dispatch(getall_request, &storage).await;

    if getall_response.status == 200 {
        println!("   总用户数: {}", getall_response.pairs.len());
        for pair in &getall_response.pairs {
            if let Some(value) = &pair.value {
                println!("   👤 {}: {:?}", pair.key, value);
            }
        }
    } else {
        println!("   获取所有用户失败: {}", getall_response.message);
    }

    println!("\n5. HDEL - 删除键:");

    let del_request = CommandRequest::new_hdel(table, "charlie");
    let del_response = dispatch(del_request, &storage).await;

    if del_response.status == 200 {
        println!("   成功删除 Charlie");
        if !del_response.values.is_empty() {
            println!("   删除的值: {:?}", del_response.values[0]);
        }
    } else {
        println!("   删除 Charlie 失败: {}", del_response.message);
    }
}

/// 批量命令演示
async fn demonstrate_batch_commands() {
    println!("\n 批量命令演示\n");

    let storage = MemDb::new();
    let table = "products";

    println!("1. HMSET - 批量设置键值对:");

    let products = vec![
        Kvpair::new("laptop", Value::string("联想 ThinkPad X1")),
        Kvpair::new("mouse", Value::string("罗技 MX Master 3")),
        Kvpair::new("keyboard", Value::string("Keychron K8 机械键盘")),
        Kvpair::new("monitor", Value::string("戴尔 4K 显示器")),
        Kvpair::new("headphones", Value::string("索尼 WH-1000XM4")),
    ];

    let hmset_request = CommandRequest::new_hmset(table, products);
    let hmset_response = dispatch(hmset_request, &storage).await;

    if hmset_response.status == 200 {
        println!("   批量设置 5 个产品成功");
    } else {
        println!("   批量设置失败: {}", hmset_response.message);
    }

    println!("\n2. HMGET - 批量获取键值:");

    let keys_to_get = vec![
        "laptop".to_string(),
        "mouse".to_string(),
        "tablet".to_string(),
        "keyboard".to_string(),
    ];
    let hmget_request = CommandRequest::new_hmget(table, keys_to_get.clone());
    let hmget_response = dispatch(hmget_request, &storage).await;

    if hmget_response.status == 200 {
        println!("   批量获取结果 (只显示存在的键):");
        for (i, value) in hmget_response.values.iter().enumerate() {
            // 注意：HMGET 只返回存在的值，所以索引可能不对应
            println!("     值 {}: {:?}", i + 1, value);
        }
    } else {
        println!("   批量获取失败: {}", hmget_response.message);
    }

    println!("\n3. HMEXIST - 批量检查存在性:");

    let keys_to_check = vec![
        "laptop".to_string(),
        "tablet".to_string(),
        "mouse".to_string(),
        "phone".to_string(),
    ];
    let hmexist_request = CommandRequest::new_hmexist(table, keys_to_check.clone());
    let hmexist_response = dispatch(hmexist_request, &storage).await;

    if hmexist_response.status == 200 {
        for (i, value) in hmexist_response.values.iter().enumerate() {
            if let Some(kv_server::pb::abi::value::Value::Bool(exists)) = &value.value {
                let key = &keys_to_check[i];
                println!(
                    "   {} {}: {}",
                    if *exists { "✅" } else { "❌" },
                    key,
                    if *exists { "存在" } else { "不存在" }
                );
            }
        }
    } else {
        println!("   批量检查失败: {}", hmexist_response.message);
    }

    println!("\n4. HMDEL - 批量删除键:");

    let keys_to_delete = vec!["mouse".to_string(), "keyboard".to_string()];
    let hmdel_request = CommandRequest::new_hmdel(table, keys_to_delete.clone());
    let hmdel_response = dispatch(hmdel_request, &storage).await;

    if hmdel_response.status == 200 {
        println!("   批量删除结果:");
        for (i, value) in hmdel_response.values.iter().enumerate() {
            println!("     删除的值 {}: {:?}", i + 1, value);
        }
    } else {
        println!("   批量删除失败: {}", hmdel_response.message);
    }

    // 显示删除后的状态
    let final_getall = CommandRequest::new_hgetall(table);
    let final_response = dispatch(final_getall, &storage).await;

    if final_response.status == 200 {
        println!("   删除后剩余产品数: {}", final_response.pairs.len());
    }
}

/// 错误处理演示
async fn demonstrate_error_handling() {
    println!("\n错误处理演示\n");

    let storage = MemDb::new();

    println!("1. 获取不存在的键:");
    let get_missing = CommandRequest::new_hget("users", "nonexistent");
    let response = dispatch(get_missing, &storage).await;

    println!("   状态码: {}", response.status);
    println!("   错误消息: {}", response.message);
    println!(
        "   是否为客户端错误: {}",
        response.status >= 400 && response.status < 500
    );

    println!("\n2. 从不存在的表获取所有数据:");
    let getall_missing = CommandRequest::new_hgetall("nonexistent_table");
    let response = dispatch(getall_missing, &storage).await;

    println!("   状态码: {}", response.status);
    println!("   错误消息: {}", response.message);

    println!("\n3. 删除不存在的键:");
    let del_missing = CommandRequest::new_hdel("users", "nonexistent");
    let response = dispatch(del_missing, &storage).await;

    println!("   状态码: {}", response.status);
    println!("   错误消息: {}", response.message);

    println!("\n4. 空的命令请求:");
    let empty_request = kv_server::CommandRequest { request_data: None };
    let response = dispatch(empty_request, &storage).await;

    println!("   状态码: {}", response.status);
    println!("   错误消息: {}", response.message);
}

/// 性能测试演示
async fn demonstrate_performance() {
    println!("\n性能测试演示\n");

    let storage = MemDb::new();
    let table = "performance_test";

    println!("1. 单个命令性能测试:");

    let start = Instant::now();

    // 单个 HSET 命令性能测试
    for i in 0..1000 {
        let key = format!("key_{}", i);
        let value = Value::string(format!("value_{}", i));
        let request = CommandRequest::new_hset(table, &key, value);
        let _ = dispatch(request, &storage).await;
    }

    let single_duration = start.elapsed();
    println!("   执行 1000 个 HSET 命令耗时: {:?}", single_duration);

    println!("\n2. 批量命令性能测试:");

    let batch_table = "batch_performance";
    let mut batch_pairs = Vec::new();

    for i in 0..1000 {
        let key = format!("batch_key_{}", i);
        let value = Value::string(format!("batch_value_{}", i));
        batch_pairs.push(Kvpair::new(key, value));
    }

    let start = Instant::now();
    let batch_request = CommandRequest::new_hmset(batch_table, batch_pairs);
    let _ = dispatch(batch_request, &storage).await;
    let batch_duration = start.elapsed();

    println!(
        "   执行 1 个 HMSET 命令（1000 键值对）耗时: {:?}",
        batch_duration
    );

    let improvement = single_duration.as_nanos() as f64 / batch_duration.as_nanos() as f64;
    println!("   批量操作性能提升: {:.2}x", improvement);

    println!("\n3. 读取性能测试:");

    let start = Instant::now();

    for i in 0..1000 {
        let key = format!("key_{}", i);
        let request = CommandRequest::new_hget(table, &key);
        let _ = dispatch(request, &storage).await;
    }

    let read_duration = start.elapsed();
    println!("   执行 1000 个 HGET 命令耗时: {:?}", read_duration);

    // 批量读取测试
    let mut keys_to_read = Vec::new();
    for i in 0..1000 {
        keys_to_read.push(format!("key_{}", i));
    }

    let start = Instant::now();
    let batch_get_request = CommandRequest::new_hmget(table, keys_to_read);
    let _ = dispatch(batch_get_request, &storage).await;
    let batch_read_duration = start.elapsed();

    println!(
        "   执行 1 个 HMGET 命令（1000 个键）耗时: {:?}",
        batch_read_duration
    );

    let read_improvement = read_duration.as_nanos() as f64 / batch_read_duration.as_nanos() as f64;
    println!("   批量读取性能提升: {:.2}x", read_improvement);
}

/// 实际应用场景演示
async fn demonstrate_real_world_scenario() {
    println!("\n实际应用场景演示 - 用户会话管理\n");

    let storage = MemDb::new();
    let sessions_table = "user_sessions";
    let users_table = "users";

    println!("场景：Web 应用的用户会话管理系统");

    println!("\n1. 用户注册和登录:");

    // 注册用户
    let users = vec![
        ("user_001", "张三 - zhang.san@example.com"),
        ("user_002", "李四 - li.si@example.com"),
        ("user_003", "王五 - wang.wu@example.com"),
    ];

    for (user_id, user_info) in users {
        let request = CommandRequest::new_hset(users_table, user_id, Value::string(user_info));
        let response = dispatch(request, &storage).await;
        println!(
            "   注册用户 {}: {}",
            user_id,
            if response.status == 200 {
                "成功"
            } else {
                "失败"
            }
        );
    }

    println!("\n2. 创建用户会话:");

    // 创建会话
    let sessions = vec![
        ("session_abc123", "user_001"),
        ("session_def456", "user_002"),
        ("session_ghi789", "user_003"),
    ];

    for (session_id, user_id) in sessions {
        let session_data = format!(
            "{{\"user_id\": \"{}\", \"login_time\": \"2024-01-15T10:30:00Z\", \"ip\": \"192.168.1.100\"}}",
            user_id
        );
        let request =
            CommandRequest::new_hset(sessions_table, session_id, Value::string(&session_data));
        let response = dispatch(request, &storage).await;
        println!(
            "   创建会话 {}: {}",
            session_id,
            if response.status == 200 {
                "成功"
            } else {
                "失败"
            }
        );
    }

    println!("\n3. 验证用户会话:");

    let session_to_check = "session_abc123";
    let check_request = CommandRequest::new_hget(sessions_table, session_to_check);
    let check_response = dispatch(check_request, &storage).await;

    if check_response.status == 200 && !check_response.values.is_empty() {
        println!("   会话 {} 有效", session_to_check);
        println!("   会话数据: {:?}", check_response.values[0]);
    } else {
        println!("   会话 {} 无效或已过期", session_to_check);
    }

    println!("\n4. 批量检查多个会话:");

    let sessions_to_check = vec![
        "session_abc123".to_string(),
        "session_invalid".to_string(),
        "session_def456".to_string(),
    ];

    let batch_check = CommandRequest::new_hmexist(sessions_table, sessions_to_check.clone());
    let batch_response = dispatch(batch_check, &storage).await;

    if batch_response.status == 200 {
        for (i, value) in batch_response.values.iter().enumerate() {
            if let Some(kv_server::pb::abi::value::Value::Bool(exists)) = &value.value {
                let session = &sessions_to_check[i];
                println!(
                    "   {} 会话 {}: {}",
                    if *exists { "✅" } else { "❌" },
                    session,
                    if *exists { "有效" } else { "无效" }
                );
            }
        }
    }

    println!("\n5. 用户注销（删除会话）:");

    let logout_session = "session_ghi789";
    let logout_request = CommandRequest::new_hdel(sessions_table, logout_session);
    let logout_response = dispatch(logout_request, &storage).await;

    if logout_response.status == 200 {
        println!("   用户注销成功，会话 {} 已删除", logout_session);
    } else {
        println!("   注销失败: {}", logout_response.message);
    }

    println!("\n6. 查看系统状态:");

    // 获取所有活跃会话
    let all_sessions_request = CommandRequest::new_hgetall(sessions_table);
    let all_sessions_response = dispatch(all_sessions_request, &storage).await;

    if all_sessions_response.status == 200 {
        println!(
            "   当前活跃会话数: {}",
            all_sessions_response.pairs.len()
        );
        for pair in &all_sessions_response.pairs {
            println!("   会话 ID: {}", pair.key);
        }
    }

    // 获取所有注册用户
    let all_users_request = CommandRequest::new_hgetall(users_table);
    let all_users_response = dispatch(all_users_request, &storage).await;

    if all_users_response.status == 200 {
        println!("   注册用户数: {}", all_users_response.pairs.len());
    }
}

#[tokio::main]
async fn main() {
    println!("KV Server 命令服务系统演示");
    println!("=======================================\n");

    demonstrate_basic_commands().await;
    demonstrate_batch_commands().await;
    demonstrate_error_handling().await;
    demonstrate_performance().await;
    demonstrate_real_world_scenario().await;

    println!("\n命令服务系统演示完成！");
    println!("\n总结:");
    println!("   - 支持 9 种 HASH 操作命令");
    println!("   - 批量操作性能显著优于单个操作");
    println!("   - 完善的错误处理机制");
    println!("   - 统一的命令响应格式");
    println!("   - 易于扩展的命令系统架构");
    println!("   - 适用于实际生产环境");
    println!("\n支持的命令:");
    println!("   - HGET/HMGET: 获取单个/多个键值");
    println!("   - HSET/HMSET: 设置单个/多个键值对");
    println!("   - HDEL/HMDEL: 删除单个/多个键");
    println!("   - HEXIST/HMEXIST: 检查单个/多个键是否存在");
    println!("   - HGETALL: 获取表中所有键值对");
}
