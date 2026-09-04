# Changelog

## Unreleased

### Added

- Coordinated consumer worker with checkpoint resume and bounded shutdown.
- Configurable `RetryPolicy`, integrated with upstream dynamic credentials providers.
- rustls/native-tls feature selection and deterministic local HTTP regression tests.

### Fixed

- Deserialize camelCase GetLogs V3 metadata correctly.
- Preserve status and raw bodies for malformed server errors and retry eligible responses.
- Reject missing, invalid, mismatched, or oversized compressed-response metadata.
- Prevent stale consumer batch handles from advancing newer checkpoints.
- Re-sign every retry attempt and avoid ambiguous network retries for write operations.
- Avoid logging STS tokens as part of signature trace messages.

### Changed

- Endpoints without a scheme now default to HTTPS.
- Request-builder `send` methods no longer allocate boxed futures.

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
