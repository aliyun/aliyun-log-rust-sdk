use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Create a new Logtail (LoongCollector) pipeline configuration in a project.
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
    /// use serde_json::json;
    ///
    /// client
    ///     .create_logtail_pipeline_config("my-project", "my-pipeline-config")
    ///     .inputs(vec![json!({
    ///         "Type": "input_file",
    ///         "FilePaths": ["/var/log/app/*.log"]
    ///     })])
    ///     .flushers(vec![json!({
    ///         "Type": "flusher_sls",
    ///         "Logstore": "my-logstore",
    ///         "TelemetryType": "logs"
    ///     })])
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_logtail_pipeline_config(
        &self,
        project: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> CreateLogtailPipelineConfigRequestBuilder {
        CreateLogtailPipelineConfigRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            config_name: config_name.as_ref().to_string(),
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

pub struct CreateLogtailPipelineConfigRequestBuilder {
    project: String,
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

impl CreateLogtailPipelineConfigRequestBuilder {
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

    pub(crate) fn build(self) -> BuildResult<CreateLogtailPipelineConfigRequest> {
        if self.task.as_ref().map_or(true, serde_json::Value::is_null) {
            check_required!(("inputs", self.inputs), ("flushers", self.flushers));
        }
        Ok((
            self.handle,
            CreateLogtailPipelineConfigRequest {
                project: self.project,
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
pub(crate) struct CreateLogtailPipelineConfigRequest {
    #[serde(skip_serializing)]
    project: String,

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

impl Request for CreateLogtailPipelineConfigRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/pipelineconfigs"
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
