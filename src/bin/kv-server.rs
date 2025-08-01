//! KV Server 启动程序
//!
//! 启动 KV 服务器并处理客户端连接

use kv_server::{
    MemDb,
    network::{KvServer, server::ServerConfig},
};
use tracing::{error, info};
// use tracing_subscriber;

#[tokio::main]
async fn main() {
    // 初始化日志系统
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("kv-server=info".parse().unwrap()),
        )
        .init();

    info!("启动 KV Server...");

    // 创建内存存储
    let storage = MemDb::new();
    info!("使用内存存储 (MemDb)");

    // 创建服务器配置
    let config = ServerConfig {
        addr: std::env::var("KV_SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:9527".to_string()),
        max_connections: std::env::var("KV_SERVER_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "1000".to_string())
            .parse()
            .unwrap_or(1000),
        connection_timeout: std::env::var("KV_SERVER_TIMEOUT")
            .unwrap_or_else(|_| "300".to_string())
            .parse()
            .unwrap_or(300),
    };

    info!("服务器配置:");
    info!("   监听地址: {}", config.addr);
    info!("   最大连接数: {}", config.max_connections);
    info!("   连接超时: {}秒", config.connection_timeout);

    // 创建并启动服务器
    let server = KvServer::new(storage, config);

    // 设置 Ctrl+C 信号处理
    let server_task = async {
        if let Err(e) = server.start().await {
            error!("服务器启动失败: {}", e);
            std::process::exit(1);
        }
    };

    let shutdown_signal = async {
        tokio::signal::ctrl_c().await.expect("无法监听 Ctrl+C 信号");
        info!("收到关闭信号，正在停止服务器...");
    };

    // 同时运行服务器和信号监听
    tokio::select! {
        _ = server_task => {
            error!("服务器意外退出");
        }
        _ = shutdown_signal => {
            info!("服务器正常关闭");
        }
    }
}
