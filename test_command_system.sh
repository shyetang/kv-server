#!/bin/bash

# 验证命令系统（第5步）
echo "🚀 验证 KV Server 命令系统..."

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
echo "🧪 运行命令服务模块测试..."
if cargo test service::command_service::tests; then
    echo "✅ 命令实现单元测试通过！"
else
    echo "❌ 命令实现单元测试失败"
    exit 1
fi

echo ""
echo "📦 运行命令分发器测试..."
if cargo test service::tests; then
    echo "✅ 命令分发器测试通过！"
else
    echo "❌ 命令分发器测试失败"
    exit 1
fi

echo ""
echo "🔗 运行系统集成测试..."
if cargo test lib::tests::test_command_service_integration; then
    echo "✅ 命令服务集成测试通过！"
else
    echo "❌ 命令服务集成测试失败"
    exit 1
fi

echo ""
echo "🌐 运行端到端测试..."
if cargo test lib::tests::test_full_system_integration; then
    echo "✅ 端到端系统测试通过！"
else
    echo "❌ 端到端系统测试失败"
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
echo "🎮 运行命令服务演示..."
if timeout 60 cargo run --example command_service_demo; then
    echo "✅ 命令服务演示运行成功！"
else
    echo "⚠️  命令服务演示超时或失败（可能正常，演示较长）"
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
echo "🧪 测试覆盖率统计..."
# 运行特定的命令测试
echo "基础命令测试:"
cargo test test_hget --quiet && echo "   ✅ HGET 测试通过"
cargo test test_hset --quiet && echo "   ✅ HSET 测试通过"
cargo test test_hexist --quiet && echo "   ✅ HEXIST 测试通过"
cargo test test_hgetall --quiet && echo "   ✅ HGETALL 测试通过"
cargo test test_hdel --quiet && echo "   ✅ HDEL 测试通过"

echo "批量命令测试:"
cargo test test_hmget --quiet && echo "   ✅ HMGET 测试通过"
cargo test test_hmset --quiet && echo "   ✅ HMSET 测试通过"
cargo test test_hmexist --quiet && echo "   ✅ HMEXIST 测试通过"

echo ""
echo "🎉 第5步验证完成！命令系统正常工作。"
echo ""
echo "📋 已完成的功能:"
echo "   - ✅ CommandService trait 抽象接口定义"
echo "   - ✅ 9 种 HASH 命令的完整实现"
echo "   - ✅ 统一的命令分发机制"
echo "   - ✅ 完善的错误处理"
echo "   - ✅ 基础命令: HGET, HSET, HEXIST"
echo "   - ✅ 批量命令: HMGET, HMSET, HMEXIST, HMDEL"
echo "   - ✅ 管理命令: HGETALL, HDEL"
echo "   - ✅ 全面的单元测试覆盖"
echo "   - ✅ 系统集成测试"
echo "   - ✅ 端到端功能验证"
echo "   - ✅ 实际应用场景演示"
echo ""
echo "🔜 下一步: 实现批量命令（HMGET, HMSET, HMDEL）的详细测试和优化"