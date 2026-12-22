use super::*;

impl crate::client::Client {
    /// Delete a MetricStore from a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the MetricStore
    /// * `name` - The name of the MetricStore to delete
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .delete_metric_store("my-project", "my-metric-store")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_metric_store(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> DeleteMetricStoreRequestBuilder {
        DeleteMetricStoreRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/metricstores/{}", name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct DeleteMetricStoreRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl DeleteMetricStoreRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<DeleteMetricStoreRequest> {
        Ok((
            self.handle,
            DeleteMetricStoreRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct DeleteMetricStoreRequest {
    project: String,
    path: String,
}

impl Request for DeleteMetricStoreRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::DELETE;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}
