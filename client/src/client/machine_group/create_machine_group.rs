use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Create a new machine group in a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `group_name` - The name of the machine group to create
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use aliyun_log_rust_sdk::MachineGroupAttribute;
    ///
    /// client
    ///     .create_machine_group("my-project", "my-machine-group")
    ///     .machine_identify_type("ip")
    ///     .machine_list(vec!["192.168.1.1".to_string(), "192.168.1.2".to_string()])
    ///     .group_attribute(MachineGroupAttribute::new().with_group_topic("app-logs"))
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_machine_group(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
    ) -> CreateMachineGroupRequestBuilder {
        CreateMachineGroupRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            group_name: group_name.as_ref().to_string(),
            group_type: None,
            group_attribute: None,
            machine_identify_type: None,
            machine_list: None,
        }
    }
}

pub struct CreateMachineGroupRequestBuilder {
    project: String,
    handle: HandleRef,
    group_name: String,
    group_type: Option<String>,
    group_attribute: Option<MachineGroupAttribute>,
    machine_identify_type: Option<String>,
    machine_list: Option<Vec<String>>,
}

impl CreateMachineGroupRequestBuilder {
    /// Set the machine group type (optional). Usually left empty `""` or `"Armory"`.
    pub fn group_type(mut self, group_type: impl Into<String>) -> Self {
        self.group_type = Some(group_type.into());
        self
    }

    /// Set the machine group attributes (optional).
    pub fn group_attribute(mut self, group_attribute: MachineGroupAttribute) -> Self {
        self.group_attribute = Some(group_attribute);
        self
    }

    /// Set the machine identifier type (required).
    ///
    /// Valid values: `"ip"` or `"userdefined"`.
    pub fn machine_identify_type(mut self, machine_identify_type: impl Into<String>) -> Self {
        self.machine_identify_type = Some(machine_identify_type.into());
        self
    }

    /// Set the list of machine identifiers (IP addresses or user-defined IDs) (required).
    pub fn machine_list(mut self, machine_list: Vec<String>) -> Self {
        self.machine_list = Some(machine_list);
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<CreateMachineGroupRequest> {
        check_required!(
            ("machine_identify_type", self.machine_identify_type),
            ("machine_list", self.machine_list)
        );
        Ok((
            self.handle,
            CreateMachineGroupRequest {
                project: self.project,
                group_name: self.group_name,
                group_type: self.group_type,
                group_attribute: self.group_attribute,
                machine_identify_type: self.machine_identify_type.unwrap(),
                machine_list: self.machine_list.unwrap(),
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct CreateMachineGroupRequest {
    #[serde(skip_serializing)]
    project: String,

    #[serde(rename = "groupName")]
    group_name: String,

    #[serde(rename = "groupType", skip_serializing_if = "Option::is_none")]
    group_type: Option<String>,

    #[serde(rename = "groupAttribute", skip_serializing_if = "Option::is_none")]
    group_attribute: Option<MachineGroupAttribute>,

    #[serde(rename = "machineIdentifyType")]
    machine_identify_type: String,

    #[serde(rename = "machineList")]
    machine_list: Vec<String>,
}

impl Request for CreateMachineGroupRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/machinegroups"
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
