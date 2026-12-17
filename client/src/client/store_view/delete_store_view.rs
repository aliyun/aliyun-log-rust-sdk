use super::*;

impl crate::client::Client {
    /// Delete a StoreView from a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the StoreView
    /// * `name` - The name of the StoreView to delete
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .delete_store_view("my-project", "my_storeview")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_store_view(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> DeleteStoreViewRequestBuilder {
        DeleteStoreViewRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/storeviews/{}", name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct DeleteStoreViewRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl DeleteStoreViewRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<DeleteStoreViewRequest> {
        Ok((
            self.handle,
            DeleteStoreViewRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct DeleteStoreViewRequest {
    project: String,
    path: String,
}

impl Request for DeleteStoreViewRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::DELETE;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}
