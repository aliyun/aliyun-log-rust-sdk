use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get details of a StoreView.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the StoreView
    /// * `name` - The name of the StoreView
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_store_view("my-project", "my_storeview")
    ///     .send()
    ///     .await?;
    /// println!("Store type: {}", resp.get_body().store_type());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_store_view(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> GetStoreViewRequestBuilder {
        GetStoreViewRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/storeviews/{}", name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetStoreViewRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetStoreViewRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetStoreViewResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetStoreViewRequest> {
        Ok((
            self.handle,
            GetStoreViewRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetStoreViewRequest {
    project: String,
    path: String,
}

impl Request for GetStoreViewRequest {
    type ResponseBody = GetStoreViewResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// StoreView details
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetStoreViewResponse {
    /// StoreView store type (`logstore` or `metricstore`)
    #[serde(rename = "storeType")]
    store_type: String,

    /// Stores included in the StoreView
    #[serde(default)]
    stores: Vec<StoreViewStore>,

    /// Creation time (Unix timestamp in seconds)
    #[serde(rename = "createTime", default)]
    create_time: i64,

    /// Last update time (Unix timestamp in seconds)
    #[serde(rename = "updateTime", default)]
    update_time: i64,
}

impl FromHttpResponse for GetStoreViewResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
