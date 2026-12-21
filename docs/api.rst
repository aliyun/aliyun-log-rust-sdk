API Reference
=============

This page provides available APIs in the Aliyun Log Service Rust SDK.

Client Configuration
-----------------------

For client configuration options, see the `Client <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html>`_ and `Config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Config.html>`_ documentation.

Project Management
------------------

APIs for managing projects, which are the top-level resource units in Log Service.

* `create_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_project>`_ - Create a new project with a globally unique name
* `update_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_project>`_ - Update project description and recycle bin settings
* `delete_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_project>`_ - Delete a project and all its associated resources
* `get_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_project>`_ - Get detailed project information including creation time and status
* `list_projects <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_projects>`_ - List all projects with pagination and filtering by name, description, or resource group

Logstore Management
-------------------

APIs for managing logstores, which are units for log storage, querying, and analysis.

* `create_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_logstore>`_ - Create a new logstore with shard count, TTL, encryption, and auto-split configuration
* `update_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_logstore>`_ - Update logstore settings including TTL, encryption, and storage tiers
* `delete_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_logstore>`_ - Delete a logstore and all its data
* `get_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logstore>`_ - Get detailed logstore information including configuration and statistics
* `list_logstores <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_logstores>`_ - List all logstores in a project with pagination and filtering by name, type, or mode
* `get_logstore_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logstore_metering_mode>`_ - Get the billing metering mode of a logstore
* `update_logstore_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_logstore_metering_mode>`_ - Update the billing metering mode of a logstore

StoreView Management
--------------------

APIs for managing StoreViews (datasets across multiple Logstores or MetricStores).

* `create_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_store_view>`_ - Create a new StoreView dataset
* `update_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_store_view>`_ - Update StoreView stores and store type
* `delete_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_store_view>`_ - Delete a StoreView dataset
* `get_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_store_view>`_ - Get StoreView details and included stores
* `list_store_views <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_store_views>`_ - List StoreViews in a project with pagination and filtering
* `get_store_view_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_store_view_index>`_ - Get index configurations for all Logstores in a StoreView

MetricStore Management
----------------------

APIs for managing MetricStores for time-series metrics storage and billing configuration.

* `create_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_metric_store>`_ - Create a new MetricStore with shard count, TTL, and metric type settings
* `update_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_metric_store>`_ - Update MetricStore settings including TTL, auto-split, and encryption
* `delete_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_metric_store>`_ - Delete a MetricStore and all its data
* `get_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_metric_store>`_ - Get detailed MetricStore configuration and metadata
* `list_metric_stores <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_metric_stores>`_ - List all MetricStores in a project with pagination and filtering
* `get_metric_store_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_metric_store_metering_mode>`_ - Get the billing metering mode of a MetricStore
* `update_metric_store_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_metric_store_metering_mode>`_ - Update the billing metering mode of a MetricStore

Index Management
----------------

APIs for managing logstore index, which enable efficient log querying and analysis.

* `create_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_index>`_ - Create index configuration with full-text search and field-specific indexes
* `update_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_index>`_ - Update index configuration to optimize query performance
* `delete_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_index>`_ - Delete index configuration
* `get_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_index>`_ - Get current index configuration including full-text and field indexes

Log Operations
--------------

APIs for writing and querying logs from logstores.

* `put_logs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.put_logs>`_ - Write logs to a logstore using Protocol Buffer format
* `put_logs_raw <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.put_logs_raw>`_ - Write raw log data to a logstore with custom compression
* `get_logs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logs>`_ - Query logs within a time range using query or SQL syntax
* `get_histograms <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_histograms>`_ - Query log distribution histograms within a time range via POST
* `pull_logs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.pull_logs>`_ - Pull logs from a specific shard for consumption
* `pull_logs_raw <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.pull_logs_raw>`_ - Pull decompressed raw protobuf bytes from a shard without deserialization
* `get_cursor <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_cursor>`_ - Get a cursor position from a specific time or location
* `get_cursor_time <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_cursor_time>`_ - Get the server timestamp corresponding to a shard cursor

Shard Management
----------------

APIs for managing and querying logstore shards.

* `list_shards <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_shards>`_ - List all shards in a logstore with their status
* `split_shard <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.split_shard>`_ - Split a readwrite shard into multiple shards
* `merge_shard <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.merge_shard>`_ - Merge adjacent readwrite shards

Consumer Group Management
-------------------------

APIs for managing consumer groups, which enable coordinated log consumption across multiple consumers.

Consumer Group
~~~~~~~~~~~~~~

* `create_consumer_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_consumer_group>`_ - Create a new consumer group
* `update_consumer_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_consumer_group>`_ - Update consumer group settings such as timeout and ordering
* `delete_consumer_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_consumer_group>`_ - Delete a consumer group and all its associated checkpoints
* `list_consumer_groups <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_consumer_groups>`_ - List all consumer groups in a logstore with their configurations

Consumption
~~~~~~~~~~~

* `consumer_group_heartbeat <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.consumer_group_heartbeat>`_ - Send heartbeat to maintain shard ownership and get assigned shards
* `get_consumer_group_checkpoint <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_consumer_group_checkpoint>`_ - Get consumption checkpoint to track shard consumption progress
* `update_consumer_group_checkpoint <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_consumer_group_checkpoint>`_ - Update consumption checkpoint

Dedicated SQL Instance Management
---------------------------------

APIs for managing Dedicated SQL compute unit (CU) configurations for a project.

* `create_sql_instance <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_sql_instance>`_ - Create a Dedicated SQL instance configuration
* `update_sql_instance <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_sql_instance>`_ - Update a Dedicated SQL instance configuration
* `get_sql_instance <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_sql_instance>`_ - Get Dedicated SQL instance configuration details

Logtail Pipeline Config Management
----------------------------------

APIs for managing new Logtail pipeline configurations (`/pipelineconfigs`).

* `create_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_logtail_pipeline_config>`_ - Create a new Logtail pipeline configuration
* `get_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logtail_pipeline_config>`_ - Get Logtail pipeline configuration details
* `update_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_logtail_pipeline_config>`_ - Update a Logtail pipeline configuration
* `delete_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_logtail_pipeline_config>`_ - Delete a Logtail pipeline configuration
* `list_logtail_pipeline_configs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_logtail_pipeline_configs>`_ - List Logtail pipeline configurations in a project

Machine Group Management
------------------------

APIs for managing machine groups, machines, and Logtail configuration bindings.

* `create_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_machine_group>`_ - Create a new machine group
* `get_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_machine_group>`_ - Get machine group details
* `update_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_machine_group>`_ - Update machine group settings and machine list
* `delete_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_machine_group>`_ - Delete a machine group
* `list_machine_groups <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_machine_groups>`_ - List machine groups in a project with pagination and filtering
* `update_machine_group_machine <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_machine_group_machine>`_ - Add or remove machines in a machine group
* `list_machines <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_machines>`_ - List connected machines in a machine group
* `apply_config_to_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.apply_config_to_machine_group>`_ - Apply a Logtail configuration to a machine group
* `remove_config_from_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.remove_config_from_machine_group>`_ - Remove a Logtail configuration from a machine group
* `get_applied_configs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_applied_configs>`_ - Get Logtail configurations applied to a machine group
* `get_applied_machine_groups <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_applied_machine_groups>`_ - Get machine groups bound to a Logtail configuration
