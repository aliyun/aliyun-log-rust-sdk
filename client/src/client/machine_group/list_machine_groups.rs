use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// List machine groups in a project with pagination and filtering.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `offset` - The offset for pagination (starting from 0)
    /// * `size` - The number of machine groups to return (page size)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .list_machine_groups("my-project", 0, 100)
    ///     .send()
    ///     .await?;
    /// println!("Total machine groups: {}", resp.get_body().total());
    /// for name in resp.get_body().machine_groups() {
    ///     println!("Machine group: {}", name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_machine_groups(
        &self,
        project: impl AsRef<str>,
        offset: i32,
        size: i32,
    ) -> ListMachineGroupsRequestBuilder {
        ListMachineGroupsRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            offset,
            size,
            group_name: None,
        }
    }
}

pub struct ListMachineGroupsRequestBuilder {
    project: String,
    handle: HandleRef,
    offset: i32,
    size: i32,
    group_name: Option<String>,
}

impl ListMachineGroupsRequestBuilder {
    /// Filter machine groups by name (supports partial matching).
    pub fn group_name(mut self, group_name: impl Into<String>) -> Self {
        self.group_name = Some(group_name.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<ListMachineGroupsResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<ListMachineGroupsRequest> {
        Ok((
            self.handle,
            ListMachineGroupsRequest {
                project: self.project,
                offset: self.offset,
                size: self.size,
                group_name: self.group_name,
            },
        ))
    }
}

pub(crate) struct ListMachineGroupsRequest {
    project: String,
    offset: i32,
    size: i32,
    group_name: Option<String>,
}

impl Request for ListMachineGroupsRequest {
    type ResponseBody = ListMachineGroupsResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/machinegroups"
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        let mut params = vec![
            ("offset".to_string(), self.offset.to_string()),
            ("size".to_string(), self.size.to_string()),
        ];
        if let Some(ref group_name) = self.group_name {
            params.push(("groupName".to_string(), group_name.clone()));
        }
        Some(params)
    }
}

/// Response containing a list of machine group names
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct ListMachineGroupsResponse {
    /// Number of machine groups returned in this response
    count: i32,

    /// Total number of machine groups matching the filter criteria
    total: i32,

    /// List of machine group names
    #[serde(rename = "machinegroups", default)]
    machine_groups: Vec<String>,
}

impl FromHttpResponse for ListMachineGroupsResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
