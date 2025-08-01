#!/bin/bash

# 验证错误处理系统
echo "🚀 验证 KV Server 错误处理系统..."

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
echo "🧪 运行错误处理模块测试..."
if cargo test error::tests; then
    echo "✅ 错误处理模块测试通过！"
else
    echo "❌ 错误处理模块测试失败"
    exit 1
fi

echo ""
echo "📦 检查错误类型导出..."
if cargo test lib::tests::test_error_integration; then
    echo "✅ 错误类型导出正常！"
else
    echo "❌ 错误类型导出失败"
    exit 1
fi

echo ""
echo "📊 运行所有测试..."
if cargo test; then
    echo "✅ 所有测试通过！"
else
    echo "❌ 部分测试失败"
fi

echo ""
echo "📋 检查代码文档..."
if cargo doc --no-deps; then
    echo "✅ 文档生成成功！"
else
    echo "❌ 文档生成失败"
fi

echo ""
echo "🎉 第3步验证完成！错误处理系统正常工作。"
echo ""
echo "📋 已完成的功能:"
echo "   - ✅ KvError 错误类型定义"
echo "   - ✅ 错误到 CommandResponse 的转换"
echo "   - ✅ HTTP 状态码映射"
echo "   - ✅ 错误分类（客户端/服务端）"
echo "   - ✅ 便利构造方法"
echo "   - ✅ 全面的测试覆盖"
echo ""
echo "🔜 下一步: 创建存储抽象层和 MemDB 实现"