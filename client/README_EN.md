# Aliyun Log Rust SDK

English | [简体中文](README.md)

This crate is rust sdk for access Aliyun Log Service.
This SDK uses [tokio](https://docs.rs/tokio/latest/tokio/) as async runtime.

Check all [supported APIs](../docs/api.rst) here.

## Quick Start

1. Add dependency

```bash
cargo add aliyun-log-rust-sdk
```

The default TLS backend is `native-tls` to preserve existing behavior. For cross-compilation or rustls, disable default features and enable `rustls-tls` explicitly:

```bash
cargo add aliyun-log-rust-sdk --no-default-features --features rustls-tls
```

2. Create a client

```rust
use aliyun_log_rust_sdk::{Client, Config, FromConfig};
let config = Config::builder()
    .endpoint("cn-hangzhou.log.aliyuncs.com")
    .access_key("access_key_id", "access_key_secret")
    .build()?;
let client = Client::from_config(config)?;
```

3. Send a request

```rust
use aliyun_log_rust_sdk::GetLogsRequest;
use chrono::Utc;
let now = Utc::now().timestamp();
let one_hour_ago = now - 3600;
let resp = client.get_logs("my-project", "my-logstore")
    .from(one_hour_ago)         // Start time (required)
    .to(now)                    // End time (required)
    .query("level:ERROR")       // Filter for error logs only
    .offset(0)                  // Start from the first log
    .line(100)                  // Return up to 100 logs
    .send()
    .await?;
```

## Credentials

See the [dynamic credentials guide](docs/credentials.md) for ECS RAM Role
prerequisites, environment credentials, provider creation helpers, and custom credentials.
