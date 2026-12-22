API 参考
========

本页面提供了阿里云日志服务 Rust SDK 中可用 API。

Client 配置
-------------

有关客户端配置选项，请参阅 `Client <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html>`_ 与 `Config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Config.html>`_ 文档。

项目管理
--------

用于管理日志项目的 API，项目是日志服务的最顶层资源单元。

* `create_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_project>`_ - 创建新的项目，项目名称必须全局唯一
* `update_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_project>`_ - 更新项目描述和回收站等配置
* `delete_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_project>`_ - 删除项目及其所有相关资源
* `get_project <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_project>`_ - 获取项目的详细信息，包括创建时间、状态等
* `list_projects <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_projects>`_ - 列出所有项目，支持分页和按名称、描述、资源组等过滤

Logstore 管理
-------------

用于管理 Logstore 的 API，Logstore 是日志存储、查询和分析的单元。

* `create_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_logstore>`_ - 创建新的 Logstore，支持配置分片数、TTL、加密、自动分裂等
* `update_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_logstore>`_ - 更新 Logstore 的配置，如 TTL、加密、热存储等
* `delete_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_logstore>`_ - 删除 Logstore 及其所有数据
* `get_logstore <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logstore>`_ - 获取 Logstore 的详细信息，包括配置和统计数据
* `list_logstores <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_logstores>`_ - 列出项目中的所有 Logstore，支持分页和按名称、类型等过滤
* `get_logstore_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logstore_metering_mode>`_ - 查询 Logstore 计量计费模式
* `update_logstore_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_logstore_metering_mode>`_ - 更新 Logstore 计量计费模式

数据集管理
----------

用于管理跨多个 Logstore 或 MetricStore 的数据集（StoreView）的 API。

* `create_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_store_view>`_ - 创建新的 StoreView 数据集
* `update_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_store_view>`_ - 更新 StoreView 包含的存储列表和类型
* `delete_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_store_view>`_ - 删除 StoreView 数据集
* `get_store_view <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_store_view>`_ - 获取 StoreView 详情
* `list_store_views <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_store_views>`_ - 列出项目中的 StoreView，支持分页和过滤
* `get_store_view_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_store_view_index>`_ - 获取 StoreView 内所有 Logstore 的索引配置

时序库管理
----------

用于管理时序库（MetricStore）及计费模式的 API。

* `create_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_metric_store>`_ - 创建新的 MetricStore，支持配置分片数、TTL、时序类型等
* `update_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_metric_store>`_ - 更新 MetricStore 的配置，如 TTL、自动分裂、加密等
* `delete_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_metric_store>`_ - 删除 MetricStore 及其所有数据
* `get_metric_store <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_metric_store>`_ - 获取 MetricStore 的详细信息
* `list_metric_stores <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_metric_stores>`_ - 列出项目中的 MetricStore，支持分页和按名称、模式过滤
* `get_metric_store_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_metric_store_metering_mode>`_ - 查询 MetricStore 计量计费模式
* `update_metric_store_metering_mode <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_metric_store_metering_mode>`_ - 更新 MetricStore 计量计费模式

索引管理
--------

用于管理 Logstore 索引的 API，索引能够实现高效的日志查询和分析。

* `create_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_index>`_ - 创建索引配置，支持全文索引和字段索引
* `update_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_index>`_ - 更新索引配置以优化查询性能
* `delete_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_index>`_ - 删除索引配置
* `get_index <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_index>`_ - 获取当前索引配置，包括全文索引和字段索引

日志操作
--------

用于向日志库写入和查询日志的 API。

* `put_logs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.put_logs>`_ - 使用 Protocol Buffer 格式向日志库写入日志
* `put_logs_raw <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.put_logs_raw>`_ - 使用自定义压缩方式向日志库写入原始日志数据
* `get_logs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logs>`_ - 从日志库查询某一时间范围内的日志，支持使用查询或 sql 等语法
* `get_histograms <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_histograms>`_ - 通过 POST 接口查询日志库中满足条件的时间分布直方图
* `pull_logs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.pull_logs>`_ - 从特定 shard 分片拉取日志以进行消费
* `pull_logs_raw <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.pull_logs_raw>`_ - 从特定 shard 拉取解压后的原始 protobuf 字节数据，不进行反序列化
* `get_cursor <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_cursor>`_ - 获取从特定时间或位置的日志游标位置
* `get_cursor_time <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_cursor_time>`_ - 根据游标获取对应的服务端时间戳

分片管理
--------

用于管理和查询日志库分片的 API。

* `list_shards <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_shards>`_ - 列出日志库中的所有分片及其状态
* `split_shard <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.split_shard>`_ - 分裂指定的读写状态分片
* `merge_shard <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.merge_shard>`_ - 合并相邻的读写状态分片

消费组管理
----------

用于管理消费组的 API，消费组可实现多个消费者之间的协调日志消费。

消费组
~~~~~~~~~~~~~~

* `create_consumer_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_consumer_group>`_ - 创建新的消费组
* `update_consumer_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_consumer_group>`_ - 更新消费组设置，如超时和顺序消费配置
* `delete_consumer_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_consumer_group>`_ - 删除消费组及其所有关联的消费位点
* `list_consumer_groups <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_consumer_groups>`_ - 列出日志库中的所有消费组及其配置

消费相关
~~~~~~~~~~

* `consumer_group_heartbeat <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.consumer_group_heartbeat>`_ - 发送心跳以维持分片所有权并获取分配的分片
* `get_consumer_group_checkpoint <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_consumer_group_checkpoint>`_ - 获取消费位点，即分片的消费进度
* `update_consumer_group_checkpoint <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_consumer_group_checkpoint>`_ - 更新消费位点

SQL 独享实例管理
----------------

用于管理 Project 的 SQL 独享版计算单元（CU）配置的 API。

* `create_sql_instance <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_sql_instance>`_ - 创建 SQL 独享实例配置
* `update_sql_instance <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_sql_instance>`_ - 更新 SQL 独享实例配置
* `get_sql_instance <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_sql_instance>`_ - 获取 SQL 独享实例配置信息

Logtail 流水线采集配置管理
--------------------------

用于管理新版 Logtail 流水线采集配置（`/pipelineconfigs`）的 API。

* `create_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_logtail_pipeline_config>`_ - 创建新版 Logtail 流水线采集配置
* `get_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_logtail_pipeline_config>`_ - 获取 Logtail 流水线采集配置详情
* `update_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_logtail_pipeline_config>`_ - 更新 Logtail 流水线采集配置
* `delete_logtail_pipeline_config <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_logtail_pipeline_config>`_ - 删除 Logtail 流水线采集配置
* `list_logtail_pipeline_configs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_logtail_pipeline_configs>`_ - 列出项目中的 Logtail 流水线采集配置

机器组管理
----------

用于管理机器组、机器列表以及采集配置绑定的 API。

* `create_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.create_machine_group>`_ - 创建新的机器组
* `get_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_machine_group>`_ - 获取机器组详细信息
* `update_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_machine_group>`_ - 更新机器组配置与机器列表
* `delete_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.delete_machine_group>`_ - 删除机器组
* `list_machine_groups <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_machine_groups>`_ - 列出项目中的机器组，支持分页与按名称过滤
* `update_machine_group_machine <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.update_machine_group_machine>`_ - 向机器组添加或移除机器
* `list_machines <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.list_machines>`_ - 列出机器组中的机器列表及心跳状态
* `apply_config_to_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.apply_config_to_machine_group>`_ - 将采集配置应用到机器组
* `remove_config_from_machine_group <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.remove_config_from_machine_group>`_ - 从机器组移除采集配置
* `get_applied_configs <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_applied_configs>`_ - 获取机器组已绑定的采集配置列表
* `get_applied_machine_groups <https://docs.rs/aliyun-log-rust-sdk/latest/aliyun_log_rust_sdk/struct.Client.html#method.get_applied_machine_groups>`_ - 获取采集配置已绑定的机器组列表
