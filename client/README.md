# aliyun-log-rust-sdk

简体中文 | [English](README_EN.md)

这是用于访问阿里云日志服务的 Rust SDK。
此 SDK 使用 [tokio](https://docs.rs/tokio/latest/tokio/) 作为异步运行时。

支持的 API 列表可参见 [api列表](../docs/api_cn.rst)。

## 快速开始

### 1. 添加依赖

```bash
cargo add aliyun-log-rust-sdk
```

默认 TLS 后端为 `native-tls`，保持现有行为。交叉编译或希望使用 rustls 时，关闭默认 feature 并显式启用 `rustls-tls`：

```bash
cargo add aliyun-log-rust-sdk --no-default-features --features rustls-tls
```

### 2. 创建客户端

```rust
use aliyun_log_rust_sdk::{Client, Config, FromConfig};

let config = Config::builder()
    .endpoint("cn-hangzhou.log.aliyuncs.com")
    .access_key("access_key_id", "access_key_secret")
    .build()?;
let client = Client::from_config(config)?;
```

### 3. 发送请求

```rust
use chrono::Utc;

let now = Utc::now().timestamp();
let one_hour_ago = now - 3600;

let resp = client.get_logs("my-project", "my-logstore")
    .from(one_hour_ago)         // 开始时间（必需）
    .to(now)                    // 结束时间（必需）
    .query("level:ERROR")       // 查询语句，遵循查询语法
    .offset(0)                  // 从第一条日志开始
    .line(100)                  // 返回最多 100 条日志
    .send()
    .await?;
```

## 凭证配置

请参见[动态凭证指南](docs/credentials_cn.md)，了解 ECS RAM Role 的前提条件、
环境变量凭证、provider 便捷创建函数和自定义凭证接入方式。
