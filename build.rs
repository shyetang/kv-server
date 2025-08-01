use std::fs;

fn main() {
    // 确保 proto 目录存在
    if !std::path::Path::new("proto").exists() {
        fs::create_dir("proto").expect("创建 proto 目录失败");
    }

    // 确保输出目录存在
    let out_dir = "src/pb";
    if !std::path::Path::new(out_dir).exists() {
        fs::create_dir_all(out_dir).expect("创建 pb 目录失败");
    }

    // 编译 protobuf 文件
    prost_build::Config::new()
        .out_dir(out_dir)
        .compile_protos(&["proto/abi.proto"], &["proto/"])
        .unwrap_or_else(|e| {
            println!("cargo:warning=编译 protobuf 文件失败: {e}");
            panic!("编译 protobuf 文件失败");
        });

    // 告诉 cargo 当 proto 文件变化时重新构建
    println!("cargo:rerun-if-changed=proto/abi.proto");
    println!("cargo:rerun-if-changed=build.rs");

    // 显式设置 PROTOC 环境变量
    if let Ok(protoc_path) = which::which("protoc") {
        println!("cargo:rustc-env=PROTOC={}", protoc_path.display());
    }
}
