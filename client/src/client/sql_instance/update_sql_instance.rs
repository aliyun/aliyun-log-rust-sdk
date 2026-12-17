use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Update the Dedicated SQL instance configuration for a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .update_sql_instance("my-project")
    ///     .cu(4)
    ///     .use_as_default(false)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_sql_instance(&self, project: impl AsRef<str>) -> UpdateSqlInstanceRequestBuilder {
        UpdateSqlInstanceRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            cu: None,
            use_as_default: None,
        }
    }
}

pub struct UpdateSqlInstanceRequestBuilder {
    project: String,
    handle: HandleRef,
    cu: Option<i32>,
    use_as_default: Option<bool>,
}

impl UpdateSqlInstanceRequestBuilder {
    /// Set the number of Compute Units (CUs) (required).
    pub fn cu(mut self, cu: i32) -> Self {
        self.cu = Some(cu);
        self
    }

    /// Set whether to enable Dedicated SQL by default for the project (required).
    pub fn use_as_default(mut self, use_as_default: bool) -> Self {
        self.use_as_default = Some(use_as_default);
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<UpdateSqlInstanceRequest> {
        check_required!(("cu", self.cu), ("use_as_default", self.use_as_default));
        Ok((
            self.handle,
            UpdateSqlInstanceRequest {
                project: self.project,
                cu: self.cu.unwrap(),
                use_as_default: self.use_as_default.unwrap(),
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct UpdateSqlInstanceRequest {
    #[serde(skip_serializing)]
    project: String,

    cu: i32,

    #[serde(rename = "useAsDefault")]
    use_as_default: bool,
}

impl Request for UpdateSqlInstanceRequest {
    const HTTP_METHOD: http::Method = http::Method::PUT;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/sqlinstance"
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
