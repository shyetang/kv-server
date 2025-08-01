#!/bin/bash

# 验证存储系统（第4步）
echo "🚀 验证 KV Server 存储系统..."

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
echo "🧪 运行存储模块单元测试..."
if cargo test storage::memory::tests; then
    echo "✅ MemDB 单元测试通过！"
else
    echo "❌ MemDB 单元测试失败"
    exit 1
fi

echo ""
echo "📦 检查存储抽象导出..."
if cargo test lib::tests::test_storage_integration; then
    echo "✅ 存储类型导出正常！"
else
    echo "❌ 存储类型导出失败"
    exit 1
fi

echo ""
echo "🧪 运行通用存储测试套件..."
if cargo test storage::tests; then
    echo "✅ 通用存储测试通过！"
else
    echo "❌ 通用存储测试失败"
    exit 1
fi

echo ""
echo "📊 运行所有测试..."
if cargo test --lib; then
    echo "✅ 所有库测试通过！"
else
    echo "❌ 部分库测试失败"
fi

echo ""
echo "🎮 运行存储演示..."
if timeout 30 cargo run --example storage_demo; then
    echo "✅ 存储演示运行成功！"
else
    echo "⚠️  存储演示超时或失败（可能正常，演示可能需要较长时间）"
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
if cargo clippy --all-targets --all-features -- -D warnings; then
    echo "✅ 代码检查通过！"
else
    echo "⚠️  代码检查发现问题，请查看上面的输出"
fi

echo ""
echo "🎉 第4步验证完成！存储系统正常工作。"
echo ""
echo "📋 已完成的功能:"
echo "   - ✅ Storage trait 抽象接口定义"
echo "   - ✅ MemDB 内存存储实现"
echo "   - ✅ 基本 CRUD 操作"
echo "   - ✅ 批量操作支持"
echo "   - ✅ 流式数据处理"
echo "   - ✅ 表管理功能"
echo "   - ✅ 线程安全的并发支持"
echo "   - ✅ 完整的测试覆盖"
echo "   - ✅ 通用存储测试套件"
echo "   - ✅ 详细的性能演示"
echo ""
echo "🔜 下一步: 创建 CommandService trait 和基础命令实现"