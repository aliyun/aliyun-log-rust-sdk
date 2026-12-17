use super::*;

impl crate::client::Client {
    /// Delete a machine group from a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the machine group
    /// * `group_name` - The name of the machine group to delete
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .delete_machine_group("my-project", "my-machine-group")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_machine_group(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
    ) -> DeleteMachineGroupRequestBuilder {
        DeleteMachineGroupRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/machinegroups/{}", group_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct DeleteMachineGroupRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl DeleteMachineGroupRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<DeleteMachineGroupRequest> {
        Ok((
            self.handle,
            DeleteMachineGroupRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct DeleteMachineGroupRequest {
    project: String,
    path: String,
}

impl Request for DeleteMachineGroupRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::DELETE;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}
