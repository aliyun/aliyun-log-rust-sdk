use super::*;

impl crate::client::Client {
    /// Delete a Logtail pipeline configuration from a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `config_name` - The name of the pipeline configuration to delete
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .delete_logtail_pipeline_config("my-project", "my-pipeline-config")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_logtail_pipeline_config(
        &self,
        project: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> DeleteLogtailPipelineConfigRequestBuilder {
        DeleteLogtailPipelineConfigRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/pipelineconfigs/{}", config_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct DeleteLogtailPipelineConfigRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl DeleteLogtailPipelineConfigRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<DeleteLogtailPipelineConfigRequest> {
        Ok((
            self.handle,
            DeleteLogtailPipelineConfigRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct DeleteLogtailPipelineConfigRequest {
    project: String,
    path: String,
}

impl Request for DeleteLogtailPipelineConfigRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::DELETE;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}
