#!/bin/bash

# 验证 KV Server 项目构建和 Protobuf 集成
echo "🚀 验证 KV Server 项目构建..."

# 检查是否在正确的目录
if [ ! -f "Cargo.toml" ]; then
    echo "❌ 错误: 请在项目根目录运行此脚本"
    exit 1
fi

echo "📁 检查项目结构..."

# 检查必要的文件
required_files=(
    "proto/abi.proto"
    "src/lib.rs"
    "src/pb/mod.rs"
    "build.rs"
)

for file in "${required_files[@]}"; do
    if [ ! -f "$file" ]; then
        echo "❌ 缺少文件: $file"
        exit 1
    else
        echo "✅ 找到文件: $file"
    fi
done

echo ""
echo "🔧 清理之前的构建..."
cargo clean

echo ""
echo "🔨 构建项目（这会触发 protobuf 编译）..."
if cargo build; then
    echo "✅ 项目构建成功！"
else
    echo "❌ 项目构建失败"
    exit 1
fi

echo ""
echo "📦 检查生成的 protobuf 文件..."
if [ -f "src/pb/abi.rs" ]; then
    echo "✅ Protobuf 代码生成成功: src/pb/abi.rs"
    echo "📏 生成文件大小: $(wc -l < src/pb/abi.rs) 行"
else
    echo "❌ Protobuf 代码生成失败"
    exit 1
fi

echo ""
echo "🧪 运行测试..."
if cargo test pb::tests; then
    echo "✅ Protobuf 测试通过！"
else
    echo "❌ Protobuf 测试失败"
    exit 1
fi

echo ""
echo "📊 运行所有测试..."
if cargo test; then
    echo "✅ 所有测试通过！"
else
    echo "❌ 部分测试失败"
    exit 1
fi

echo ""
echo "🎉 验证完成！项目构建和 Protobuf 集成正常工作。"
echo ""
echo "📋 项目状态总结:"
echo "   - ✅ 项目结构正确"
echo "   - ✅ Protobuf 编译正常"
echo "   - ✅ 代码生成成功"
echo "   - ✅ 测试全部通过"
echo ""
echo "🔜 下一步: 开始实现错误处理和存储抽象层"