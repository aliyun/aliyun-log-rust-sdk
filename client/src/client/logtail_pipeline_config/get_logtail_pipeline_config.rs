use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get details of a Logtail pipeline configuration.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `config_name` - The name of the pipeline configuration
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_logtail_pipeline_config("my-project", "my-pipeline-config")
    ///     .send()
    ///     .await?;
    /// println!("Config name: {}", resp.get_body().config_name());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_logtail_pipeline_config(
        &self,
        project: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> GetLogtailPipelineConfigRequestBuilder {
        GetLogtailPipelineConfigRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/pipelineconfigs/{}", config_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetLogtailPipelineConfigRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetLogtailPipelineConfigRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetLogtailPipelineConfigResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetLogtailPipelineConfigRequest> {
        Ok((
            self.handle,
            GetLogtailPipelineConfigRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetLogtailPipelineConfigRequest {
    project: String,
    path: String,
}

impl Request for GetLogtailPipelineConfigRequest {
    type ResponseBody = GetLogtailPipelineConfigResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Logtail pipeline configuration details
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetLogtailPipelineConfigResponse {
    /// Pipeline configuration name
    #[serde(rename = "configName", default)]
    config_name: String,

    /// Global pipeline configuration
    global: Option<serde_json::Value>,

    /// Input plugin configurations
    inputs: Option<Vec<serde_json::Value>>,

    /// Processor plugin configurations
    processors: Option<Vec<serde_json::Value>>,

    /// Aggregator plugin configurations
    aggregators: Option<Vec<serde_json::Value>>,

    /// Flusher plugin configurations
    flushers: Option<Vec<serde_json::Value>>,

    /// Task configuration
    task: Option<serde_json::Value>,

    /// Sample logs
    #[serde(rename = "logSample")]
    log_sample: Option<String>,

    /// Creation time (Unix timestamp in seconds)
    #[serde(rename = "createTime", default)]
    create_time: i64,

    /// Last modification time (Unix timestamp in seconds)
    #[serde(rename = "lastModifyTime", default)]
    last_modify_time: i64,
}

impl FromHttpResponse for GetLogtailPipelineConfigResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
