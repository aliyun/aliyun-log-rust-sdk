use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get the Logtail configurations applied to a machine group.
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
    ///     .get_applied_configs("my-project", "my-machine-group")
    ///     .send()
    ///     .await?;
    /// println!("Applied configs: {:?}", resp.get_body().configs());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_applied_configs(
        &self,
        project: impl AsRef<str>,
        group_name: impl AsRef<str>,
    ) -> GetAppliedConfigsRequestBuilder {
        GetAppliedConfigsRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/machinegroups/{}/configs", group_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetAppliedConfigsRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetAppliedConfigsRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetAppliedConfigsResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetAppliedConfigsRequest> {
        Ok((
            self.handle,
            GetAppliedConfigsRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetAppliedConfigsRequest {
    project: String,
    path: String,
}

impl Request for GetAppliedConfigsRequest {
    type ResponseBody = GetAppliedConfigsResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Response containing the Logtail configurations applied to a machine group
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetAppliedConfigsResponse {
    /// Number of applied configurations
    count: i32,

    /// Names of applied Logtail configurations
    #[serde(default)]
    configs: Vec<String>,
}

impl FromHttpResponse for GetAppliedConfigsResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
