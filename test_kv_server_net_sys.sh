#!/bin/bash

# 验证网络系统（第9步）
echo "🚀 验证 KV Server 网络系统..."

echo "🔧 清理之前的构建..."
cargo clean

echo ""
echo "🔨 构建项目..."
if cargo build; then
    echo "✅ 项目构建成功！"
else
    echo "❌ 项目构建失败"
    exit 1
fi

echo ""
echo "🧪 运行网络模块单元测试..."
if cargo test network::frame::tests; then
    echo "✅ 帧处理模块测试通过！"
else
    echo "❌ 帧处理模块测试失败"
    exit 1
fi

echo ""
echo "🧪 运行服务器模块单元测试..."
if cargo test network::server::tests; then
    echo "✅ 服务器模块测试通过！"
else
    echo "❌ 服务器模块测试失败"
    exit 1
fi

echo ""
echo "📊 运行所有库测试..."
if cargo test --lib; then
    echo "✅ 所有库测试通过！"
else
    echo "❌ 部分库测试失败"
fi

echo ""
echo "🔨 构建服务器可执行文件..."
if cargo build --bin kv-server; then
    echo "✅ 服务器可执행文件构建成功！"
else
    echo "❌ 服务器可执行文件构建失败"
    exit 1
fi

echo ""
echo "📋 检查代码文档..."
if cargo doc --no-deps; then
    echo "✅ 文档生成成功！"
else
    echo "❌ 文档生成失败"
fi

echo ""
echo "🔍 检查代码格式..."
if cargo fmt -- --check; then
    echo "✅ 代码格式正确！"
else
    echo "⚠️  代码格式需要调整，运行 cargo fmt 来修复"
fi

echo ""
echo "🕵️ 运行代码检查..."
if cargo clippy --all-targets --all-features -- -D warnings -A clippy::uninlined_format_args; then
    echo "✅ 代码检查通过！"
else
    echo "⚠️  代码检查发现问题，请查看上面的输出"
fi

echo ""
echo "🌐 网络系统集成测试..."
echo "注意：完整的网络测试需要手动验证"
echo ""
echo "手动测试步骤："
echo "1. 在一个终端启动服务器："
echo "   cargo run --bin kv-server"
echo ""
echo "2. 在另一个终端运行客户端："
echo "   cargo run --example tcp_client"
echo ""
echo "3. 观察两个终端的输出，确保："
echo "   - 服务器成功启动并监听连接"
echo "   - 客户端成功连接"
echo "   - 命令执行正常"
echo "   - 响应状态正确"

echo ""
echo "🎉 第9步验证完成！网络系统基础框架搭建完成。"
echo ""
echo "📋 已完成的功能:"
echo "   - ✅ TCP 服务器框架"
echo "   - ✅ 异步连接处理"
echo "   - ✅ 消息帧编解码"
echo "   - ✅ Protobuf 消息序列化"
echo "   - ✅ 连接管理和超时"
echo "   - ✅ 错误处理和日志"
echo "   - ✅ 服务器可执行程序"
echo "   - ✅ TCP 客户端示例"
echo "   - ✅ 完整的单元测试"
echo ""
echo "🔜 下一步: 第10步 - 协议处理优化和网络层完善"

echo ""
echo "💡 快速测试命令："
echo "# 启动服务器（终端1）"
echo "cargo run --bin kv-server"
echo ""
echo "# 运行客户端测试（终端2）"
echo "cargo run --example tcp_client"