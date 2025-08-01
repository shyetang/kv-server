//! 错误处理系统使用示例
//!
//! 展示如何创建、使用和处理 KV Server 中的各种错误类型

use kv_server::{CommandResponse, KvError, Result};

/// 模拟的键值存储操作
fn simulate_get_operation(table: &str, key: &str) -> Result<String> {
    match (table, key) {
        ("users", "alice") => Ok("Alice Smith".to_string()),
        ("users", "bob") => Ok("Bob Jones".to_string()),
        ("products", _) => Err(KvError::table_not_found(table)),
        (_, "unknown") => Err(KvError::not_found(table, key)),
        _ => Err(KvError::internal_error("模拟的内部错误")),
    }
}

/// 模拟的键值存储设置操作
fn simulate_set_operation(table: &str, key: &str, value: &str) -> Result<()> {
    if key.is_empty() {
        return Err(KvError::invalid_command("键不能为空"));
    }

    if value.len() > 1000 {
        return Err(KvError::invalid_command("值太长，最大长度为1000字符"));
    }

    if table == "readonly" {
        return Err(KvError::UnsupportedOperation("表为只读模式".to_string()));
    }

    println!("成功设置 {table}:{key} = {value}");

    Ok(())
}

/// 错误处理示例函数
fn demonstrate_error_handling() {
    println!("KV Server 错误处理系统演示\n");

    // 1. 成功的操作
    println!("1. 成功操作:");
    match simulate_get_operation("users", "alice") {
        Ok(value) => println!("   获取成功: {value}"),
        Err(e) => println!("   错误: {e}"),
    }

    // 2. 键不存在错误
    println!("\n2. 键不存在错误:");
    match simulate_get_operation("users", "unknown") {
        Ok(value) => println!("   获取成功: {value}"),
        Err(e) => {
            println!("   错误: {}", e);
            println!("   状态码: {}", e.status_code());
            println!(
                "   🏷️  错误类型: {}",
                if e.is_client_error() {
                    "客户端错误"
                } else {
                    "服务端错误"
                }
            );
        }
    }

    // 3. 表不存在错误
    println!("\n3. 表不存在错误:");
    match simulate_get_operation("products", "laptop") {
        Ok(value) => println!("   获取成功: {}", value),
        Err(e) => {
            println!("   错误: {}", e);
            println!("   状态码: {}", e.status_code());
        }
    }

    // 4. 无效命令错误
    println!("\n4. 无效命令错误:");
    match simulate_set_operation("users", "", "test") {
        Ok(()) => println!("   设置成功"),
        Err(e) => {
            println!("   错误: {}", e);
            println!("   状态码: {}", e.status_code());
        }
    }

    // 5. 不支持的操作
    println!("\n5. 不支持的操作:");
    match simulate_set_operation("readonly", "key1", "value1") {
        Ok(()) => println!("   设置成功"),
        Err(e) => {
            println!("   错误: {}", e);
            println!("   状态码: {}", e.status_code());
        }
    }

    // 6. 错误转换为 CommandResponse
    println!("\n6. 错误转换为 CommandResponse:");
    let error = KvError::not_found("users", "charlie");
    let response: CommandResponse = error.into();
    println!("   响应状态: {}", response.status);
    println!("   响应消息: {}", response.message);
    println!("   值数量: {}", response.values.len());
    println!("   键值对数量: {}", response.pairs.len());
}

/// 错误类型创建示例
fn demonstrate_error_types() {
    println!("\n错误类型创建示例:");

    // 使用便利方法创建错误
    let errors = vec![
        KvError::not_found("users", "missing_user"),
        KvError::table_not_found("missing_table"),
        KvError::invalid_command("格式错误的命令"),
        KvError::storage_error("磁盘空间不足"),
        KvError::internal_error("意外错误"),
    ];

    for (i, err) in errors.iter().enumerate() {
        println!("   {}. {} (状态码: {})", i + 1, err, err.status_code());
    }
}

/// 错误链和转换示例
fn demonstrate_error_conversion() {
    println!("\n错误转换示例:");

    // 从 std::io::Error 转换
    let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "权限被拒绝");
    let kv_error: KvError = io_error.into();
    println!("   IO错误 -> KV错误: {}", kv_error);

    // 创建复杂的错误类型
    let value_type_error = KvError::InvalidValueType {
        expected: "字符串".to_string(),
        actual: "整数".to_string(),
    };
    println!("   值类型错误: {}", value_type_error);
}

fn main() {
    demonstrate_error_handling();
    demonstrate_error_types();
    demonstrate_error_conversion();

    println!("\n错误处理系统演示完成！");
    println!("\n总结:");
    println!("   - 明确的错误类型分类");
    println!("   - HTTP 状态码映射");
    println!("   - 自动错误转换");
    println!("   - 中文错误消息");
    println!("   - 便利的构造方法");
}
