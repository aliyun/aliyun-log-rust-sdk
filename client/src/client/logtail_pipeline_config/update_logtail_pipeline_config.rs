use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Update an existing Logtail (LoongCollector) pipeline configuration.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `config_name` - The name of the pipeline configuration to update
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use serde_json::json;
    ///
    /// client
    ///     .update_logtail_pipeline_config("my-project", "my-pipeline-config")
    ///     .inputs(vec![json!({
    ///         "Type": "input_file",
    ///         "FilePaths": ["/var/log/app/*.log"]
    ///     })])
    ///     .flushers(vec![json!({
    ///         "Type": "flusher_sls",
    ///         "Logstore": "my-logstore",
    ///         "TelemetryType": "logs"
    ///     })])
    ///     .log_sample("2026-01-01 00:00:00 INFO updated")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_logtail_pipeline_config(
        &self,
        project: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> UpdateLogtailPipelineConfigRequestBuilder {
        let config_name = config_name.as_ref().to_string();
        UpdateLogtailPipelineConfigRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/pipelineconfigs/{config_name}"),
            handle: self.handle.clone(),
            config_name,
            inputs: None,
            flushers: None,
            processors: None,
            aggregators: None,
            global: None,
            task: None,
            log_sample: None,
        }
    }
}

pub struct UpdateLogtailPipelineConfigRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    config_name: String,
    inputs: Option<Vec<serde_json::Value>>,
    flushers: Option<Vec<serde_json::Value>>,
    processors: Option<Vec<serde_json::Value>>,
    aggregators: Option<Vec<serde_json::Value>>,
    global: Option<serde_json::Value>,
    task: Option<serde_json::Value>,
    log_sample: Option<String>,
}

impl UpdateLogtailPipelineConfigRequestBuilder {
    /// Set the list of input plugins (required when `task` is not set).
    pub fn inputs(mut self, inputs: Vec<serde_json::Value>) -> Self {
        self.inputs = Some(inputs);
        self
    }

    /// Set the list of flusher plugins (required when `task` is not set).
    pub fn flushers(mut self, flushers: Vec<serde_json::Value>) -> Self {
        self.flushers = Some(flushers);
        self
    }

    /// Set the list of processor plugins (optional).
    pub fn processors(mut self, processors: Vec<serde_json::Value>) -> Self {
        self.processors = Some(processors);
        self
    }

    /// Set the list of aggregator plugins (optional).
    pub fn aggregators(mut self, aggregators: Vec<serde_json::Value>) -> Self {
        self.aggregators = Some(aggregators);
        self
    }

    /// Set the global configuration object (optional).
    pub fn global(mut self, global: serde_json::Value) -> Self {
        self.global = Some(global);
        self
    }

    /// Set the task configuration object for task-based pipelines (optional).
    pub fn task(mut self, task: serde_json::Value) -> Self {
        self.task = Some(task);
        self
    }

    /// Set sample logs (optional).
    pub fn log_sample(mut self, log_sample: impl Into<String>) -> Self {
        self.log_sample = Some(log_sample.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<UpdateLogtailPipelineConfigRequest> {
        if self.task.as_ref().map_or(true, serde_json::Value::is_null) {
            check_required!(("inputs", self.inputs), ("flushers", self.flushers));
        }
        Ok((
            self.handle,
            UpdateLogtailPipelineConfigRequest {
                project: self.project,
                path: self.path,
                config_name: self.config_name,
                inputs: self.inputs,
                flushers: self.flushers,
                processors: self.processors,
                aggregators: self.aggregators,
                global: self.global,
                task: self.task,
                log_sample: self.log_sample,
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct UpdateLogtailPipelineConfigRequest {
    #[serde(skip_serializing)]
    project: String,

    #[serde(skip_serializing)]
    path: String,

    #[serde(rename = "configName")]
    config_name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    inputs: Option<Vec<serde_json::Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    flushers: Option<Vec<serde_json::Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    processors: Option<Vec<serde_json::Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    aggregators: Option<Vec<serde_json::Value>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    global: Option<serde_json::Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    task: Option<serde_json::Value>,

    #[serde(rename = "logSample", skip_serializing_if = "Option::is_none")]
    log_sample: Option<String>,
}

impl Request for UpdateLogtailPipelineConfigRequest {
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
