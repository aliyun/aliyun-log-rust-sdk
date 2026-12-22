# Changelog

## [0.4.2]

### Fixed

- Deserialize camelCase metadata fields in `GetLogsMeta` and `PhraseQueryInfoV3` with explicit `#[serde(rename = "...")]` mappings (#50).
- Reject zero `connection_timeout` and `request_timeout` values in `ConfigBuilder::build` (#51).
- Preserve raw response body and HTTP status inside `Error::ResponseParse(ResponseError)` when JSON decoding fails (adding `ResponseError::raw_body()`, `ResponseError::http_status()`, and `ResponseError::request_id()`), and retry non-JSON `500..=503` responses (#54).
- Validate `x-log-bodyrawsize` during response decompression when `x-log-compresstype` is set, rejecting missing, invalid, or oversized headers and checking decompressed size against `x-log-bodyrawsize` (#55).

### Changed

- Validate endpoints with `url::Url` instead of `regex` and `lazy_static`, removing `regex` from `aliyun-log-rust-sdk` runtime dependencies and moving `lazy_static` to dev-dependencies (#52).

## [0.4.1]

### Added

- **Selectable TLS Backend**: Added `native-tls` (default) and `rustls-tls` features in `aliyun-log-rust-sdk` and forwarded them in `aliyun-log-producer` (`0.2.1`), allowing consumers to disable default features and use `rustls` (`ring` + `webpki-roots`) without OpenSSL.

### Changed

- Upgraded `reqwest` minimum version from `0.12.15` to `0.12.28` with explicit non-TLS default features (`charset`, `http2`, `system-proxy`).

## [0.4.0]

### Added

- **Query APIs**:
  - `get_histograms` - Query log distribution histograms via POST `/logstores/{logstore}/histograms`

- **Shard & Cursor APIs**:
  - `get_cursor_time` - Get server timestamp for a shard cursor
  - `split_shard` - Split a readwrite shard
  - `merge_shard` - Merge adjacent readwrite shards

- **Logstore Metering Mode APIs**:
  - `get_logstore_metering_mode` - Get billing metering mode of a logstore
  - `update_logstore_metering_mode` - Update billing metering mode of a logstore

- **Dedicated SQL Instance APIs**:
  - `create_sql_instance` - Create Dedicated SQL instance configuration
  - `update_sql_instance` - Update Dedicated SQL instance configuration
  - `get_sql_instance` - Get Dedicated SQL instance configuration

- **Logtail Pipeline Config APIs**:
  - `create_logtail_pipeline_config` - Create a Logtail pipeline configuration
  - `get_logtail_pipeline_config` - Get Logtail pipeline configuration details
  - `update_logtail_pipeline_config` - Update a Logtail pipeline configuration
  - `delete_logtail_pipeline_config` - Delete a Logtail pipeline configuration
  - `list_logtail_pipeline_configs` - List Logtail pipeline configurations with pagination and filtering

- **StoreView APIs**:
  - `create_store_view` - Create a StoreView dataset
  - `get_store_view` - Get StoreView details
  - `update_store_view` - Update StoreView configuration
  - `delete_store_view` - Delete a StoreView dataset
  - `list_store_views` - List StoreViews with pagination and filtering
  - `get_store_view_index` - Get index configurations for Logstores in a StoreView

- **MetricStore APIs**:
  - `create_metric_store` - Create a MetricStore
  - `get_metric_store` - Get MetricStore details
  - `update_metric_store` - Update MetricStore configuration
  - `delete_metric_store` - Delete a MetricStore
  - `list_metric_stores` - List MetricStores with pagination and filtering
  - `get_metric_store_metering_mode` - Get billing metering mode of a MetricStore
  - `update_metric_store_metering_mode` - Update billing metering mode of a MetricStore

- **Machine Group & Machine APIs**:
  - `create_machine_group` - Create a machine group
  - `get_machine_group` - Get machine group details
  - `update_machine_group` - Update machine group configuration
  - `delete_machine_group` - Delete a machine group
  - `list_machine_groups` - List machine groups with pagination and filtering
  - `update_machine_group_machine` - Add or remove machines in a machine group
  - `list_machines` - List connected machines in a machine group
  - `apply_config_to_machine_group` - Apply a Logtail configuration to a machine group
  - `remove_config_from_machine_group` - Remove a Logtail configuration from a machine group
  - `get_applied_configs` - Get Logtail configurations applied to a machine group
  - `get_applied_machine_groups` - Get machine groups bound to a Logtail configuration

### Changed

- Derive `Debug` and `Clone` for `Index` (and its nested types) and `Clone` for response models.
- Unify string request-builder setters across `Client` APIs (`get_logs`, `pull_logs`, `pull_logs_raw`, and newly added APIs) to accept `impl Into<String>`.
- Bump `aliyun-log-producer` to `0.2.0` to depend on `aliyun-log-rust-sdk` `0.4.0`.

## [0.3.4]

### Changed

- Switch V1 request signature algorithm in `aliyun-log-sdk-sign` from `hmac-sha1` to `hmac-sha256`.

## [0.3.1]

### Fixed

- Serialize the GetLogs limit as `line` so the service respects the requested number of logs for non-SQL queries (#13).
- Preserve `.lines()` as a compatible alias for `.line()`, and update README examples and pagination documentation.

## [0.3.0]

### Added

- **New Raw Data API**: Added `pull_logs_raw` for retrieving raw protobuf bytes
  - `pull_logs_raw` - Pull decompressed raw protobuf bytes from a shard without deserialization
  - Returns `bytes::Bytes` containing raw Protocol Buffer data
  - Supports all the same parameters as `pull_logs`: `cursor`, `end_cursor`, `count`, `query`, `query_id`
  - Useful for scenarios requiring direct protobuf data access or custom processing pipelines

## [0.2.0]

### Added

- **Project Management APIs**: Complete support for project management
  - `create_project` - Create a new project with configuration options
  - `update_project` - Update project description and settings
  - `delete_project` - Delete an existing project
  - `get_project` - Get detailed project information
  - `list_projects` - List projects with pagination and filtering support

- **Logstore Management APIs**: Complete support for logstore management
  - `create_logstore` - Create a new logstore with shard count, TTL, and advanced configurations
  - `update_logstore` - Update logstore settings including TTL, encryption, and storage tiers
  - `delete_logstore` - Delete a logstore and all its data
  - `get_logstore` - Get detailed logstore information and configuration
  - `list_logstores` - List logstores with pagination and filtering support

- **Index Management APIs**: Complete support for logstore index configuration
  - `create_index` - Create index configuration with full-text and field indexes
  - `update_index` - Update index configuration for better query performance
  - `delete_index` - Delete index configuration
  - `get_index` - Get current index configuration details

- **Consumer Group APIs**: Complete support for consumer group management
  - `create_consumer_group` - Create a consumer group for coordinated log consumption
  - `update_consumer_group` - Update consumer group configuration
  - `delete_consumer_group` - Delete a consumer group
  - `list_consumer_groups` - List all consumer groups in a logstore
  - `consumer_group_heartbeat` - Send heartbeat to maintain shard ownership
  - `get_consumer_group_checkpoint` - Get consumption checkpoints
  - `update_consumer_group_checkpoint` - Update consumption progress

### Changed

- Parameter validation now provides clearer error messages indicating which parameter is missing

## [0.1.0]

### Added

- Basic Log Service operations:
  - `put_logs()`: Write logs to a logstore
  - `put_logs_raw()`: Write raw log data
  - `get_logs()`: Query logs with filtering and time range support
  - `pull_logs()`: Pull logs from a specific shard
  - `get_cursor()`: Get cursor position for log consumption
  - `list_shards()`: List all shards in a logstore

[0.1.0]: https://github.com/aliyun/aliyun-log-rust-sdk/releases/tag/v0.1.0
