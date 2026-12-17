use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get the machine groups to which a Logtail configuration is applied.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the configuration
    /// * `config_name` - The name of the Logtail configuration
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_applied_machine_groups("my-project", "my-config")
    ///     .send()
    ///     .await?;
    /// println!("Applied machine groups: {:?}", resp.get_body().machine_groups());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_applied_machine_groups(
        &self,
        project: impl AsRef<str>,
        config_name: impl AsRef<str>,
    ) -> GetAppliedMachineGroupsRequestBuilder {
        GetAppliedMachineGroupsRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/configs/{}/machinegroups", config_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetAppliedMachineGroupsRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetAppliedMachineGroupsRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetAppliedMachineGroupsResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetAppliedMachineGroupsRequest> {
        Ok((
            self.handle,
            GetAppliedMachineGroupsRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetAppliedMachineGroupsRequest {
    project: String,
    path: String,
}

impl Request for GetAppliedMachineGroupsRequest {
    type ResponseBody = GetAppliedMachineGroupsResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Response containing the machine groups bound to a Logtail configuration
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetAppliedMachineGroupsResponse {
    /// Number of bound machine groups
    count: i32,

    /// Names of bound machine groups
    #[serde(rename = "machinegroups", default)]
    machine_groups: Vec<String>,
}

impl FromHttpResponse for GetAppliedMachineGroupsResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
