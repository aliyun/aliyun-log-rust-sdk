use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get the Dedicated SQL instance configuration of a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_sql_instance("my-project")
    ///     .send()
    ///     .await?;
    /// for instance in resp.get_body().sql_instances() {
    ///     println!(
    ///         "SQL instance {}: {} CU, default={:?}",
    ///         instance.name(),
    ///         instance.cu(),
    ///         instance.use_as_default()
    ///     );
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_sql_instance(&self, project: impl AsRef<str>) -> GetSqlInstanceRequestBuilder {
        GetSqlInstanceRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetSqlInstanceRequestBuilder {
    project: String,
    handle: HandleRef,
}

impl GetSqlInstanceRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetSqlInstanceResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetSqlInstanceRequest> {
        Ok((
            self.handle,
            GetSqlInstanceRequest {
                project: self.project,
            },
        ))
    }
}

pub(crate) struct GetSqlInstanceRequest {
    project: String,
}

impl Request for GetSqlInstanceRequest {
    type ResponseBody = GetSqlInstanceResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/sqlinstance"
    }
}

/// Dedicated SQL instance details
#[derive(Debug, Clone, Deserialize, Getters)]
#[getset(get = "pub")]
pub struct SqlInstance {
    /// Instance name (typically `"group1"`)
    name: String,

    /// Maximum Compute Units (CUs) configured for Dedicated SQL
    cu: i32,

    /// Creation time (Unix timestamp in seconds)
    #[serde(rename = "createTime")]
    create_time: i64,

    /// Last update time (Unix timestamp in seconds)
    #[serde(rename = "updateTime")]
    update_time: i64,

    /// Whether Dedicated SQL is enabled by default for the project
    #[serde(rename = "useAsDefault")]
    use_as_default: Option<bool>,
}

/// Response containing Dedicated SQL instance configurations
#[derive(Debug, Default, Getters)]
pub struct GetSqlInstanceResponse {
    /// List of Dedicated SQL instances for the project
    #[getset(get = "pub")]
    sql_instances: Vec<SqlInstance>,
}

impl FromHttpResponse for GetSqlInstanceResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        // Compatibility: when a project has no Dedicated SQL instance configured,
        // SLS returns HTTP 200 with an empty body (`content-length: 0`) instead of `[]`.
        if body.is_empty() {
            return Ok(GetSqlInstanceResponse {
                sql_instances: Vec::new(),
            });
        }
        let sql_instances: Vec<SqlInstance> = parse_json_response(body.as_ref(), http_headers)?;
        Ok(GetSqlInstanceResponse { sql_instances })
    }
}
