//! TCP 客户端示例
//!
//! 演示如何连接到 KV Server 并执行各种命令

use kv_server::network::frame::{decode_response, encode_request, read_frame, write_frame};
use kv_server::{CommandRequest, Kvpair, Value};
use std::time::Instant;
use tokio::net::TcpStream;
use tracing::{debug, error, info};

/// 简单的 KV 客户端
pub struct KvClient {
    stream: TcpStream,
}

impl KvClient {
    /// 连接到 KV 服务器
    pub async fn connect(addr: &str) -> Result<Self, Box<dyn std::error::Error>> {
        info!("连接到服务器: {}", addr);
        let stream = TcpStream::connect(addr).await?;
        info!("连接成功");

        Ok(Self { stream })
    }

    /// 发送命令并接收响应
    pub async fn execute(
        &mut self,
        request: CommandRequest,
    ) -> Result<kv_server::CommandResponse, Box<dyn std::error::Error>> {
        debug!("发送命令请求");

        // 编码请求
        let encoded = encode_request(&request)?;

        // 发送请求帧
        write_frame(&mut self.stream, &encoded).await?;

        // 读取响应帧
        let response_frame = read_frame(&mut self.stream).await?;

        match response_frame {
            Some(frame) => {
                // 解码响应
                let response = decode_response(&frame)?;
                debug!("收到响应，状态码: {}", response.status);
                Ok(response)
            }
            None => {
                error!("连接已关闭");
                Err("连接已关闭".into())
            }
        }
    }

    /// 关闭连接
    pub async fn close(self) {
        info!("🔌 关闭连接");
        drop(self.stream);
    }
}

/// 基本命令演示
async fn demonstrate_basic_commands(
    client: &mut KvClient,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("基本命令演示\n");

    // 1. HSET - 设置值
    println!("1. 设置用户数据:");
    let users = vec![
        ("alice", "Alice Smith - 软件工程师"),
        ("bob", "Bob Jones - 产品经理"),
        ("charlie", "Charlie Brown - 设计师"),
    ];

    for (key, desc) in users {
        let request = CommandRequest::new_hset("users", key, Value::string(desc));
        let response = client.execute(request).await?;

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

    // 2. HGET - 获取值
    println!("\n2. 获取用户信息:");
    let request = CommandRequest::new_hget("users", "alice");
    let response = client.execute(request).await?;

    if response.status == 200 && !response.values.is_empty() {
        println!("   Alice: {:?}", response.values[0]);
    } else {
        println!("   获取 Alice 失败: {}", response.message);
    }

    // 3. HEXIST - 检查存在性
    println!("\n3. 检查用户是否存在:");
    let users_to_check = vec!["alice", "bob", "david"];
    for user in users_to_check {
        let request = CommandRequest::new_hexist("users", user);
        let response = client.execute(request).await?;

        if response.status == 200 && !response.values.is_empty() {
            if let Some(kv_server::pb::abi::value::Value::Bool(exists)) = &response.values[0].value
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

    // 4. HGETALL - 获取所有数据
    println!("\n4. 获取所有用户:");
    let request = CommandRequest::new_hgetall("users");
    let response = client.execute(request).await?;

    if response.status == 200 {
        println!("   总用户数: {}", response.pairs.len());
        for pair in &response.pairs {
            if let Some(value) = &pair.value {
                println!("   👤 {}: {:?}", pair.key, value);
            }
        }
    } else {
        println!("   获取所有用户失败: {}", response.message);
    }

    // 5. HDEL - 删除用户
    println!("\n5. 删除用户:");
    let request = CommandRequest::new_hdel("users", "charlie");
    let response = client.execute(request).await?;

    if response.status == 200 {
        println!("   成功删除 Charlie");
    } else {
        println!("   删除失败: {}", response.message);
    }

    Ok(())
}

/// 批量命令演示
async fn demonstrate_batch_commands(
    client: &mut KvClient,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n批量命令演示\n");

    // 1. HMSET - 批量设置
    println!("1. 批量设置产品信息:");
    let products = vec![
        Kvpair::new("laptop", Value::string("联想 ThinkPad X1")),
        Kvpair::new("mouse", Value::string("罗技 MX Master 3")),
        Kvpair::new("keyboard", Value::string("Keychron K8")),
        Kvpair::new("monitor", Value::string("戴尔 4K 显示器")),
        Kvpair::new("headphones", Value::string("索尼 WH-1000XM4")),
    ];

    let request = CommandRequest::new_hmset("products", products);
    let response = client.execute(request).await?;

    if response.status == 200 {
        println!("   批量设置 5 个产品成功");
    } else {
        println!("   批量设置失败: {}", response.message);
    }

    // 2. HMGET - 批量获取
    println!("\n2. 批量获取产品信息:");
    let keys = vec![
        "laptop".to_string(),
        "mouse".to_string(),
        "tablet".to_string(),
    ];
    let request = CommandRequest::new_hmget("products", keys);
    let response = client.execute(request).await?;

    if response.status == 200 {
        println!("   获取到 {} 个产品信息:", response.values.len());
        for (i, value) in response.values.iter().enumerate() {
            println!("     {}. {:?}", i + 1, value);
        }
    } else {
        println!("   批量获取失败: {}", response.message);
    }

    // 3. HMEXIST - 批量检查存在性
    println!("\n3. 批量检查产品是否存在:");
    let check_keys = vec![
        "laptop".to_string(),
        "tablet".to_string(),
        "mouse".to_string(),
    ];
    let request = CommandRequest::new_hmexist("products", check_keys.clone());
    let response = client.execute(request).await?;

    if response.status == 200 {
        for (i, value) in response.values.iter().enumerate() {
            if let Some(kv_server::pb::abi::value::Value::Bool(exists)) = &value.value {
                let key = &check_keys[i];
                println!(
                    "   {} {}: {}",
                    if *exists { "✅" } else { "❌" },
                    key,
                    if *exists { "存在" } else { "不存在" }
                );
            }
        }
    }

    Ok(())
}

/// 性能测试演示
async fn demonstrate_performance(client: &mut KvClient) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n⚡ 性能测试演示\n");

    // 1. 单个命令性能测试
    println!("1. 单个命令性能测试:");
    let start = Instant::now();

    for i in 0..100 {
        let key = format!("perf_key_{}", i);
        let value = Value::string(format!("performance_value_{}", i));
        let request = CommandRequest::new_hset("performance", &key, value);
        let _ = client.execute(request).await?;
    }

    let single_duration = start.elapsed();
    println!("   执行 100 个 HSET 命令耗时: {:?}", single_duration);

    // 2. 批量命令性能测试
    println!("\n2. 批量命令性能测试:");
    let mut batch_pairs = Vec::new();
    for i in 0..100 {
        let key = format!("batch_key_{}", i);
        let value = Value::string(format!("batch_value_{}", i));
        batch_pairs.push(Kvpair::new(key, value));
    }

    let start = Instant::now();
    let request = CommandRequest::new_hmset("batch_performance", batch_pairs);
    let _ = client.execute(request).await?;
    let batch_duration = start.elapsed();

    println!(
        "   执行 1 个 HMSET 命令（100 键值对）耗时: {:?}",
        batch_duration
    );

    if batch_duration.as_nanos() > 0 {
        let improvement = single_duration.as_nanos() as f64 / batch_duration.as_nanos() as f64;
        println!("   批量操作性能提升: {:.2}x", improvement);
    }

    Ok(())
}

/// 错误处理演示
async fn demonstrate_error_handling(
    client: &mut KvClient,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n错误处理演示\n");

    // 1. 获取不存在的键
    println!("1. 获取不存在的键:");
    let request = CommandRequest::new_hget("users", "nonexistent");
    let response = client.execute(request).await?;

    println!("   状态码: {}", response.status);
    println!("   错误消息: {}", response.message);

    // 2. 从不存在的表获取数据
    println!("\n2. 从不存在的表获取数据:");
    let request = CommandRequest::new_hgetall("nonexistent_table");
    let response = client.execute(request).await?;

    println!("   状态码: {}", response.status);
    println!("   错误消息: {}", response.message);

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_env_filter("tcp_client=info,kv_server=debug")
        .init();

    // 从环境变量或使用默认地址
    let server_addr =
        std::env::var("KV_SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:9527".to_string());

    println!("KV Server TCP 客户端演示");
    println!("=============================\n");
    println!("连接到服务器: {}", server_addr);
    println!("请确保服务器正在运行：cargo run --bin kv-server\n");

    // 连接到服务器
    let mut client = match KvClient::connect(&server_addr).await {
        Ok(client) => client,
        Err(e) => {
            error!("连接失败: {}", e);
            println!("无法连接到服务器: {}", e);
            println!("请先启动服务器：cargo run --bin kv-server");
            return Err(e);
        }
    };

    // 执行各种演示
    if let Err(e) = demonstrate_basic_commands(&mut client).await {
        error!("基本命令演示失败: {}", e);
    }

    if let Err(e) = demonstrate_batch_commands(&mut client).await {
        error!("批量命令演示失败: {}", e);
    }

    if let Err(e) = demonstrate_performance(&mut client).await {
        error!("性能测试失败: {}", e);
    }

    if let Err(e) = demonstrate_error_handling(&mut client).await {
        error!("错误处理演示失败: {}", e);
    }

    // 关闭连接
    client.close().await;

    println!("\n客户端演示完成！");
    println!("\n总结:");
    println!("   - 成功连接到 KV Server");
    println!("   - 执行了基本的 CRUD 操作");
    println!("   - 测试了批量操作的性能优势");
    println!("   - 验证了错误处理机制");
    println!("   - 展示了完整的网络通信流程");

    Ok(())
}
