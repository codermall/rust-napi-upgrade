### 生成 napi 文件时报错问题
报错信息：“Undefined symbols for architecture arm64”. 

这个错误是典型的 macOS 链接问题，特别是对于 Apple Silicon (arm64) 架构。错误信息显示链接器找不到 Node-API 的符号（如 _napi_add_env_cleanup_hook, _napi_call_function 等），这是因为链接器没有正确链接 Node.js 的库。  

解决方案：  
1. 添加必要的链接器标志
在你的项目根目录创建或修改 .cargo/config.toml 文件，添加以下内容：  
```bash
mkdir -p .cargo
cat > .cargo/config.toml <<EOF
[target.aarch64-apple-darwin]
rustflags = [
    "-C", "link-arg=-undefined",
    "-C", "link-arg=dynamic_lookup",
]

[target.x86_64-apple-darwin]
rustflags = [
    "-C", "link-arg=-undefined",
    "-C", "link-arg=dynamic_lookup",
]
EOF
```
2. 更新 Cargo.toml 依赖
确保使用最新版本的 napi 相关库：  

我在这里将 napi 和 napi-derive 的版本设置为3版本了：  
```toml
[package]
name = "rust_napi_upgrade"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
napi = { version = "3", features = ["napi8"]}
napi-derive = "3"
```
3. 设置环境变量
在终端运行：  
```bash
export RUSTFLAGS="-C link-arg=-undefined -C link-arg=dynamic_lookup"
```
4. 清除缓存并重建
```bash
# 清理缓存
cargo clean

# 删除 node_modules 和构建产物
rm -rf node_modules target

# 重新安装依赖
npm install

# 尝试本地构建测试
cargo build --release

# 如果 cargo build 成功，再用 napi 构建
npx napi build --platform --release
```

### 指定输出目录
指定输出目录：`napi build --platform --release --output-dir ./dist`  

当然也可以指定平台等。  

### napi
1. 创建项目
```bash
cargo new --lib rust_napi
cd rust_napi
```
2. 修改 `Cargo.toml`
```toml

[package]
name = "rust_napi"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]  # 编译为动态库

[dependencies]
napi = { version = "3", features = ["napi8", "tokio_rt"]}
napi-derive = "3"
```
3. 编写Rust代码 (src/lib.rs)
```rust
use napi_derive::napi;
use napi::bindgen_prelude::*;
#[napi]
pub async fn run() -> Result<()> {}
```
4. 构建Node插件
```bash
# 安装构建工具
npm install -g @napi-rs/cli

# 编译本地插件 (生成 .node 文件)
napi build --platform --release
```
项目本地需要安装 `npm install @napi-rs/cli -D`