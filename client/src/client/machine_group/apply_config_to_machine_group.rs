use super::*;

impl crate::client::Client {
    /// Apply a Logtail configuration to a machine group.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `group_name` - The name of the machine group
    /// * `config_name` - The name of the Logtail configuration
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .apply_config_to_machine_group("my-project", "my-machine-group", "my-config")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn apply_config_to_machine_group(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> ApplyConfigToMachineGroupRequestBuilder {
        ApplyConfigToMachineGroupRequestBuilder {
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

pub struct ApplyConfigToMachineGroupRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl ApplyConfigToMachineGroupRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<ApplyConfigToMachineGroupRequest> {
        Ok((
            self.handle,
            ApplyConfigToMachineGroupRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct ApplyConfigToMachineGroupRequest {
    project: String,
    path: String,
}

impl Request for ApplyConfigToMachineGroupRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::PUT;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}
