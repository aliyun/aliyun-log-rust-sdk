use super::*;
use crate::RequestErrorKind;

impl crate::client::Client {
    /// Add or remove machines in an existing machine group.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the machine group
    /// * `group_name` - The name of the machine group
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use aliyun_log_rust_sdk::MachineGroupMachineAction;
    ///
    /// client
    ///     .update_machine_group_machine("my-project", "my-machine-group")
    ///     .action(MachineGroupMachineAction::Add)
    ///     .machines(vec!["192.168.1.10".to_string()])
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_machine_group_machine(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
    ) -> UpdateMachineGroupMachineRequestBuilder {
        UpdateMachineGroupMachineRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/machinegroups/{}/machines", group_name.as_ref()),
            handle: self.handle.clone(),
            action: None,
            machines: None,
        }
    }
}

pub struct UpdateMachineGroupMachineRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    action: Option<MachineGroupMachineAction>,
    machines: Option<Vec<String>>,
}

impl UpdateMachineGroupMachineRequestBuilder {
    /// Set the operation to perform on the machines (`Add` or `Delete`) (required).
    pub fn action(mut self, action: MachineGroupMachineAction) -> Self {
        self.action = Some(action);
        self
    }

    /// Set the list of machine identifiers (IPs or user-defined IDs) to add or remove (required).
    pub fn machines(mut self, machines: Vec<String>) -> Self {
        self.machines = Some(machines);
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<UpdateMachineGroupMachineRequest> {
        check_required!(("action", self.action), ("machines", self.machines));
        Ok((
            self.handle,
            UpdateMachineGroupMachineRequest {
                project: self.project,
                path: self.path,
                action: self.action.unwrap(),
                machines: self.machines.unwrap(),
            },
        ))
    }
}

pub(crate) struct UpdateMachineGroupMachineRequest {
    project: String,
    path: String,
    action: MachineGroupMachineAction,
    machines: Vec<String>,
}

impl Request for UpdateMachineGroupMachineRequest {
    const HTTP_METHOD: http::Method = http::Method::PUT;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        Some(vec![(
            "action".to_string(),
            self.action.as_str().to_string(),
        )])
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self.machines).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
