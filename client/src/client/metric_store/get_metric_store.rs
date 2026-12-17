use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get details of a MetricStore.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the MetricStore
    /// * `name` - The name of the MetricStore
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_metric_store("my-project", "my-metric-store")
    ///     .send()
    ///     .await?;
    /// println!("TTL: {} days", resp.get_body().ttl());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_metric_store(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> GetMetricStoreRequestBuilder {
        GetMetricStoreRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/metricstores/{}", name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetMetricStoreRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetMetricStoreRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetMetricStoreResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetMetricStoreRequest> {
        Ok((
            self.handle,
            GetMetricStoreRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetMetricStoreRequest {
    project: String,
    path: String,
}

impl Request for GetMetricStoreRequest {
    type ResponseBody = GetMetricStoreResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// MetricStore details
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetMetricStoreResponse {
    /// MetricStore name
    name: String,

    /// Number of shards
    #[serde(rename = "shardCount")]
    shard_count: i32,

    /// Data retention time in days
    ttl: i32,

    /// Whether metadata appending is enabled
    #[serde(rename = "appendMeta", default)]
    append_meta: bool,

    /// Whether auto-splitting is enabled
    #[serde(rename = "autoSplit", default)]
    auto_split: bool,

    /// Maximum number of shards when auto-splitting
    #[serde(rename = "maxSplitShard")]
    max_split_shard: Option<i32>,

    /// MetricStore mode
    mode: Option<String>,

    /// Metric type (e.g., `prometheus`)
    #[serde(rename = "metricType")]
    metric_type: Option<String>,

    /// Hot storage TTL in days
    hot_ttl: Option<i32>,

    /// Infrequent access TTL in days
    #[serde(rename = "infrequentAccessTTL")]
    infrequent_access_ttl: Option<i32>,

    /// IngestProcessor ID
    #[serde(rename = "processorId")]
    processor_id: Option<String>,

    /// Resource group ID
    #[serde(rename = "resourceGroupId")]
    resource_group_id: Option<String>,

    /// Encryption configuration
    #[serde(rename = "encryptConf")]
    encrypt_conf: Option<MetricStoreEncryptConf>,

    /// Creation time (Unix timestamp in seconds)
    #[serde(rename = "createTime", default)]
    create_time: i64,

    /// Last modification time (Unix timestamp in seconds)
    #[serde(rename = "lastModifyTime", default)]
    last_modify_time: i64,
}

impl FromHttpResponse for GetMetricStoreResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
