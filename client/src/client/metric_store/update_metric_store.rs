use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Update an existing MetricStore configuration.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the MetricStore
    /// * `name` - The name of the MetricStore to update
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .update_metric_store("my-project", "my-metric-store")
    ///     .ttl(60)
    ///     .auto_split(true)
    ///     .max_split_shard(64)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_metric_store(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> UpdateMetricStoreRequestBuilder {
        UpdateMetricStoreRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/metricstores/{}", name.as_ref()),
            handle: self.handle.clone(),
            ttl: None,
            mode: None,
            metric_type: None,
            auto_split: None,
            max_split_shard: None,
            append_meta: None,
            hot_ttl: None,
            infrequent_access_ttl: None,
            encrypt_conf: None,
        }
    }
}

pub struct UpdateMetricStoreRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    ttl: Option<i32>,
    mode: Option<String>,
    metric_type: Option<String>,
    auto_split: Option<bool>,
    max_split_shard: Option<i32>,
    append_meta: Option<bool>,
    hot_ttl: Option<i32>,
    infrequent_access_ttl: Option<i32>,
    encrypt_conf: Option<MetricStoreEncryptConf>,
}

impl UpdateMetricStoreRequestBuilder {
    /// Set the data retention time in days (optional).
    pub fn ttl(mut self, days: i32) -> Self {
        self.ttl = Some(days);
        self
    }

    /// Set the MetricStore mode (optional).
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }

    /// Set the metric type (optional).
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

    /// Set hot storage TTL in days (optional; when updating tiered TTLs, `ttl` must also be set).
    pub fn hot_ttl(mut self, days: i32) -> Self {
        self.hot_ttl = Some(days);
        self
    }

    /// Set infrequent access TTL in days (optional; when updating tiered TTLs, `ttl` must also be set).
    pub fn infrequent_access_ttl(mut self, days: i32) -> Self {
        self.infrequent_access_ttl = Some(days);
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

    pub(crate) fn build(self) -> BuildResult<UpdateMetricStoreRequest> {
        Ok((
            self.handle,
            UpdateMetricStoreRequest {
                project: self.project,
                path: self.path,
                ttl: self.ttl,
                mode: self.mode,
                metric_type: self.metric_type,
                auto_split: self.auto_split,
                max_split_shard: self.max_split_shard,
                append_meta: self.append_meta,
                hot_ttl: self.hot_ttl,
                infrequent_access_ttl: self.infrequent_access_ttl,
                encrypt_conf: self.encrypt_conf,
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct UpdateMetricStoreRequest {
    #[serde(skip_serializing)]
    project: String,

    #[serde(skip_serializing)]
    path: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    ttl: Option<i32>,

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

    #[serde(rename = "encryptConf", skip_serializing_if = "Option::is_none")]
    encrypt_conf: Option<MetricStoreEncryptConf>,
}

impl Request for UpdateMetricStoreRequest {
    const HTTP_METHOD: http::Method = http::Method::PUT;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
