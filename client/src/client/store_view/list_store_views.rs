use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// List StoreViews in a project with pagination and filtering.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `offset` - The offset for pagination (starting from 0)
    /// * `size` - The number of StoreViews to return (page size)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .list_store_views("my-project", 0, 100)
    ///     .store_type("logstore")
    ///     .send()
    ///     .await?;
    /// for name in resp.get_body().store_views() {
    ///     println!("StoreView: {}", name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_store_views(
        &self,
        project: impl AsRef<str>,
        offset: i32,
        size: i32,
    ) -> ListStoreViewsRequestBuilder {
        ListStoreViewsRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            offset,
            size,
            name: None,
            store_type: None,
        }
    }
}

pub struct ListStoreViewsRequestBuilder {
    project: String,
    handle: HandleRef,
    offset: i32,
    size: i32,
    name: Option<String>,
    store_type: Option<String>,
}

impl ListStoreViewsRequestBuilder {
    /// Filter StoreViews by name (supports partial matching).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Filter StoreViews by store type (`"logstore"` or `"metricstore"`).
    pub fn store_type(mut self, store_type: impl Into<String>) -> Self {
        self.store_type = Some(store_type.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<ListStoreViewsResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<ListStoreViewsRequest> {
        Ok((
            self.handle,
            ListStoreViewsRequest {
                project: self.project,
                offset: self.offset,
                size: self.size,
                name: self.name,
                store_type: self.store_type,
            },
        ))
    }
}

pub(crate) struct ListStoreViewsRequest {
    project: String,
    offset: i32,
    size: i32,
    name: Option<String>,
    store_type: Option<String>,
}

impl Request for ListStoreViewsRequest {
    type ResponseBody = ListStoreViewsResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/storeviews"
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        let mut params = vec![
            ("offset".to_string(), self.offset.to_string()),
            ("size".to_string(), self.size.to_string()),
        ];
        if let Some(ref name) = self.name {
            params.push(("name".to_string(), name.clone()));
        }
        if let Some(ref store_type) = self.store_type {
            params.push(("storeType".to_string(), store_type.clone()));
        }
        Some(params)
    }
}

/// Response containing a list of StoreView names
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct ListStoreViewsResponse {
    /// Number of StoreViews returned in this response
    count: i32,

    /// Total number of StoreViews matching the filter criteria
    total: i32,

    /// List of StoreView names
    #[serde(rename = "storeviews", default)]
    store_views: Vec<String>,
}

impl FromHttpResponse for ListStoreViewsResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
