use super::*;

impl crate::client::Client {
    /// Remove a Logtail configuration from a machine group.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `group_name` - The name of the machine group
    /// * `config_name` - The name of the Logtail configuration to remove
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .remove_config_from_machine_group("my-project", "my-machine-group", "my-config")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove_config_from_machine_group(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> RemoveConfigFromMachineGroupRequestBuilder {
        RemoveConfigFromMachineGroupRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!(
                "/machinegroups/{}/configs/{}",
                group_name.as_ref(),
                config_name.as_ref()
            ),
            handle: self.handle.clone(),
        }
    }
}

pub struct RemoveConfigFromMachineGroupRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl RemoveConfigFromMachineGroupRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<RemoveConfigFromMachineGroupRequest> {
        Ok((
            self.handle,
            RemoveConfigFromMachineGroupRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct RemoveConfigFromMachineGroupRequest {
    project: String,
    path: String,
}

impl Request for RemoveConfigFromMachineGroupRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::DELETE;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}
