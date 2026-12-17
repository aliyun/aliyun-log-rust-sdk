use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get details of a machine group.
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
    /// let resp = client
    ///     .get_machine_group("my-project", "my-machine-group")
    ///     .send()
    ///     .await?;
    /// println!("Machines: {:?}", resp.get_body().machine_list());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_machine_group(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
    ) -> GetMachineGroupRequestBuilder {
        GetMachineGroupRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/machinegroups/{}", group_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetMachineGroupRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetMachineGroupRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetMachineGroupResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetMachineGroupRequest> {
        Ok((
            self.handle,
            GetMachineGroupRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetMachineGroupRequest {
    project: String,
    path: String,
}

impl Request for GetMachineGroupRequest {
    type ResponseBody = GetMachineGroupResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Machine group details
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetMachineGroupResponse {
    /// Machine group name
    #[serde(rename = "groupName")]
    group_name: String,

    /// Machine group type
    #[serde(rename = "groupType", default)]
    group_type: String,

    /// Machine group attributes
    #[serde(rename = "groupAttribute")]
    group_attribute: Option<MachineGroupAttribute>,

    /// Machine identifier type (`ip` or `userdefined`)
    #[serde(rename = "machineIdentifyType")]
    machine_identify_type: String,

    /// Machine identifiers in the group
    #[serde(rename = "machineList", default)]
    machine_list: Vec<String>,

    /// Creation time (Unix timestamp in seconds)
    #[serde(rename = "createTime", default)]
    create_time: i64,

    /// Last modification time (Unix timestamp in seconds)
    #[serde(rename = "lastModifyTime", default)]
    last_modify_time: i64,
}

impl FromHttpResponse for GetMachineGroupResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
