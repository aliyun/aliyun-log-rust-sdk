use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Create a new MetricStore in a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `name` - The name of the MetricStore to create
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .create_metric_store("my-project", "my-metric-store")
    ///     .shard_count(2)
    ///     .ttl(30)
    ///     .metric_type("prometheus")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_metric_store(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> CreateMetricStoreRequestBuilder {
        CreateMetricStoreRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            name: name.as_ref().to_string(),
            shard_count: None,
            ttl: None,
            mode: None,
            metric_type: None,
            auto_split: None,
            max_split_shard: None,
            append_meta: None,
            hot_ttl: None,
            infrequent_access_ttl: None,
            resource_group_id: None,
            encrypt_conf: None,
        }
    }
}

pub struct CreateMetricStoreRequestBuilder {
    project: String,
    handle: HandleRef,
    name: String,
    shard_count: Option<i32>,
    ttl: Option<i32>,
    mode: Option<String>,
    metric_type: Option<String>,
    auto_split: Option<bool>,
    max_split_shard: Option<i32>,
    append_meta: Option<bool>,
    hot_ttl: Option<i32>,
    infrequent_access_ttl: Option<i32>,
    resource_group_id: Option<String>,
    encrypt_conf: Option<MetricStoreEncryptConf>,
}

impl CreateMetricStoreRequestBuilder {
    /// Set the number of shards (required).
    pub fn shard_count(mut self, count: i32) -> Self {
        self.shard_count = Some(count);
        self
    }

    /// Set the data retention time in days (required).
    pub fn ttl(mut self, days: i32) -> Self {
        self.ttl = Some(days);
        self
    }

    /// Set the MetricStore mode (optional, e.g., `"standard"`).
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }

    /// Set the metric type (optional, e.g., `"prometheus"`).
    pub fn metric_type(mut self, metric_type: impl Into<String>) -> Self {
        self.metric_type = Some(metric_type.into());
        self
    }

    /// Set whether to automatically split shards (optional).
    pub fn auto_split(mut self, enabled: bool) -> Self {
        self.auto_split = Some(enabled);
        self
    }

    /// Set the maximum number of shards when auto-splitting (optional).
    pub fn max_split_shard(mut self, max: i32) -> Self {
        self.max_split_shard = Some(max);
        self
    }

    /// Set whether to append client IP and arrival time metadata (optional).
    pub fn append_meta(mut self, enabled: bool) -> Self {
        self.append_meta = Some(enabled);
        self
    }

    /// Set hot storage TTL in days (optional).
    pub fn hot_ttl(mut self, days: i32) -> Self {
        self.hot_ttl = Some(days);
        self
    }

    /// Set infrequent access TTL in days (optional).
    pub fn infrequent_access_ttl(mut self, days: i32) -> Self {
        self.infrequent_access_ttl = Some(days);
        self
    }

    /// Set the resource group ID (optional).
    pub fn resource_group_id(mut self, resource_group_id: impl Into<String>) -> Self {
        self.resource_group_id = Some(resource_group_id.into());
        self
    }

    /// Set encryption configuration (optional).
    pub fn encrypt_conf(mut self, encrypt_conf: MetricStoreEncryptConf) -> Self {
        self.encrypt_conf = Some(encrypt_conf);
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<CreateMetricStoreRequest> {
        check_required!(("shard_count", self.shard_count), ("ttl", self.ttl));
        Ok((
            self.handle,
            CreateMetricStoreRequest {
                project: self.project,
                name: self.name,
                shard_count: self.shard_count.unwrap(),
                ttl: self.ttl.unwrap(),
                mode: self.mode,
                metric_type: self.metric_type,
                auto_split: self.auto_split,
                max_split_shard: self.max_split_shard,
                append_meta: self.append_meta,
                hot_ttl: self.hot_ttl,
                infrequent_access_ttl: self.infrequent_access_ttl,
                resource_group_id: self.resource_group_id,
                encrypt_conf: self.encrypt_conf,
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct CreateMetricStoreRequest {
    #[serde(skip_serializing)]
    project: String,

    name: String,

    #[serde(rename = "shardCount")]
    shard_count: i32,

    ttl: i32,

    #[serde(skip_serializing_if = "Option::is_none")]
    mode: Option<String>,

    #[serde(rename = "metricType", skip_serializing_if = "Option::is_none")]
    metric_type: Option<String>,

    #[serde(rename = "autoSplit", skip_serializing_if = "Option::is_none")]
    auto_split: Option<bool>,

    #[serde(rename = "maxSplitShard", skip_serializing_if = "Option::is_none")]
    max_split_shard: Option<i32>,

    #[serde(rename = "appendMeta", skip_serializing_if = "Option::is_none")]
    append_meta: Option<bool>,

    #[serde(rename = "hot_ttl", skip_serializing_if = "Option::is_none")]
    hot_ttl: Option<i32>,

    #[serde(
        rename = "infrequentAccessTTL",
        skip_serializing_if = "Option::is_none"
    )]
    infrequent_access_ttl: Option<i32>,

    #[serde(rename = "resourceGroupId", skip_serializing_if = "Option::is_none")]
    resource_group_id: Option<String>,

    #[serde(rename = "encryptConf", skip_serializing_if = "Option::is_none")]
    encrypt_conf: Option<MetricStoreEncryptConf>,
}

impl Request for CreateMetricStoreRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/metricstores"
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
