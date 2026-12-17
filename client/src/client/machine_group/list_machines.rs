use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// List machines connected to Log Service in a machine group.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the machine group
    /// * `group_name` - The name of the machine group
    /// * `offset` - The offset for pagination (starting from 0)
    /// * `size` - The number of machines to return (page size)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .list_machines("my-project", "my-machine-group", 0, 100)
    ///     .send()
    ///     .await?;
    /// for machine in resp.get_body().machines() {
    ///     println!("Machine IP: {}, Last heartbeat: {}", machine.ip(), machine.last_heartbeat_time());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_machines(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
        offset: i32,
        size: i32,
    ) -> ListMachinesRequestBuilder {
        ListMachinesRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/machinegroups/{}/machines", group_name.as_ref()),
            handle: self.handle.clone(),
            offset,
            size,
        }
    }
}

pub struct ListMachinesRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    offset: i32,
    size: i32,
}

impl ListMachinesRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<ListMachinesResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<ListMachinesRequest> {
        Ok((
            self.handle,
            ListMachinesRequest {
                project: self.project,
                path: self.path,
                offset: self.offset,
                size: self.size,
            },
        ))
    }
}

pub(crate) struct ListMachinesRequest {
    project: String,
    path: String,
    offset: i32,
    size: i32,
}

impl Request for ListMachinesRequest {
    type ResponseBody = ListMachinesResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        Some(vec![
            ("offset".to_string(), self.offset.to_string()),
            ("size".to_string(), self.size.to_string()),
        ])
    }
}

/// Machine status details
#[derive(Debug, Clone, Deserialize, Getters)]
#[getset(get = "pub")]
pub struct Machine {
    /// IP address of the machine
    #[serde(default)]
    ip: String,

    /// Unique identifier of the machine
    #[serde(rename = "machine-uniqueid", default)]
    machine_uniqueid: String,

    /// User-defined identifier of the machine
    #[serde(rename = "userdefined-id", default)]
    userdefined_id: String,

    /// Host ID of the machine
    #[serde(rename = "host-id", default)]
    host_id: String,

    /// Last heartbeat time (Unix timestamp in seconds)
    #[serde(rename = "lastHeartbeatTime", default)]
    last_heartbeat_time: i64,
}

/// Response containing a list of machines in a machine group
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct ListMachinesResponse {
    /// Number of machines returned in this response
    count: i32,

    /// Total number of machines in the machine group
    total: i32,

    /// List of machines
    #[serde(default)]
    machines: Vec<Machine>,
}

impl FromHttpResponse for ListMachinesResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
