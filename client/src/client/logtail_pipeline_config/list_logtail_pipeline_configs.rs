use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// List Logtail pipeline configurations in a project with pagination and filtering.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `offset` - The offset for pagination (starting from 0)
    /// * `size` - The number of configurations to return (page size)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .list_logtail_pipeline_configs("my-project", 0, 100)
    ///     .logstore_name("my-logstore")
    ///     .send()
    ///     .await?;
    /// for config in resp.get_body().configs() {
    ///     println!("Pipeline config: {}", config);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_logtail_pipeline_configs(
        &self,
        project: impl AsRef<str>,
        offset: i32,
        size: i32,
    ) -> ListLogtailPipelineConfigsRequestBuilder {
        ListLogtailPipelineConfigsRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            offset,
            size,
            config_name: None,
            logstore_name: None,
            config_type: None,
        }
    }
}

pub struct ListLogtailPipelineConfigsRequestBuilder {
    project: String,
    handle: HandleRef,
    offset: i32,
    size: i32,
    config_name: Option<String>,
    logstore_name: Option<String>,
    config_type: Option<String>,
}

impl ListLogtailPipelineConfigsRequestBuilder {
    /// Filter pipeline configurations by config name.
    pub fn config_name(mut self, config_name: impl Into<String>) -> Self {
        self.config_name = Some(config_name.into());
        self
    }

    /// Filter pipeline configurations by target Logstore name.
    pub fn logstore_name(mut self, logstore_name: impl Into<String>) -> Self {
        self.logstore_name = Some(logstore_name.into());
        self
    }

    /// Filter pipeline configurations by config type.
    pub fn config_type(mut self, config_type: impl Into<String>) -> Self {
        self.config_type = Some(config_type.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<ListLogtailPipelineConfigsResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<ListLogtailPipelineConfigsRequest> {
        Ok((
            self.handle,
            ListLogtailPipelineConfigsRequest {
                project: self.project,
                offset: self.offset,
                size: self.size,
                config_name: self.config_name,
                logstore_name: self.logstore_name,
                config_type: self.config_type,
            },
        ))
    }
}

pub(crate) struct ListLogtailPipelineConfigsRequest {
    project: String,
    offset: i32,
    size: i32,
    config_name: Option<String>,
    logstore_name: Option<String>,
    config_type: Option<String>,
}

impl Request for ListLogtailPipelineConfigsRequest {
    type ResponseBody = ListLogtailPipelineConfigsResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/pipelineconfigs"
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        let mut params = vec![
            ("offset".to_string(), self.offset.to_string()),
            ("size".to_string(), self.size.to_string()),
        ];
        if let Some(ref config_name) = self.config_name {
            params.push(("configName".to_string(), config_name.clone()));
        }
        if let Some(ref logstore_name) = self.logstore_name {
            params.push(("logstoreName".to_string(), logstore_name.clone()));
        }
        if let Some(ref config_type) = self.config_type {
            params.push(("configType".to_string(), config_type.clone()));
        }
        Some(params)
    }
}

/// Response containing a list of Logtail pipeline configuration names
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct ListLogtailPipelineConfigsResponse {
    /// Number of configurations returned in this response
    count: i32,

    /// Total number of configurations matching the filter criteria
    total: i32,

    /// List of pipeline configuration names
    #[serde(default)]
    configs: Vec<String>,
}

impl FromHttpResponse for ListLogtailPipelineConfigsResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
