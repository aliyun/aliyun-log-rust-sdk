use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// List MetricStores in a project with pagination and filtering.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `offset` - The offset for pagination (starting from 0)
    /// * `size` - The number of MetricStores to return (page size)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .list_metric_stores("my-project", 0, 100)
    ///     .send()
    ///     .await?;
    /// for store in resp.get_body().metric_stores() {
    ///     println!("MetricStore: {}", store);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_metric_stores(
        &self,
        project: impl AsRef<str>,
        offset: i32,
        size: i32,
    ) -> ListMetricStoresRequestBuilder {
        ListMetricStoresRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            offset,
            size,
            name: None,
            mode: None,
        }
    }
}

pub struct ListMetricStoresRequestBuilder {
    project: String,
    handle: HandleRef,
    offset: i32,
    size: i32,
    name: Option<String>,
    mode: Option<String>,
}

impl ListMetricStoresRequestBuilder {
    /// Filter MetricStores by name (supports partial matching).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Filter MetricStores by mode (e.g., `"standard"`).
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<ListMetricStoresResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<ListMetricStoresRequest> {
        Ok((
            self.handle,
            ListMetricStoresRequest {
                project: self.project,
                offset: self.offset,
                size: self.size,
                name: self.name,
                mode: self.mode,
            },
        ))
    }
}

pub(crate) struct ListMetricStoresRequest {
    project: String,
    offset: i32,
    size: i32,
    name: Option<String>,
    mode: Option<String>,
}

impl Request for ListMetricStoresRequest {
    type ResponseBody = ListMetricStoresResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/metricstores"
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        let mut params = vec![
            ("offset".to_string(), self.offset.to_string()),
            ("size".to_string(), self.size.to_string()),
        ];
        if let Some(ref name) = self.name {
            params.push(("name".to_string(), name.clone()));
        }
        if let Some(ref mode) = self.mode {
            params.push(("mode".to_string(), mode.clone()));
        }
        Some(params)
    }
}

/// Response containing a list of MetricStore names
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct ListMetricStoresResponse {
    /// Number of MetricStores returned in this response
    count: i32,

    /// Total number of MetricStores matching the filter criteria
    total: i32,

    /// List of MetricStore names
    #[serde(rename = "metricstores", default)]
    metric_stores: Vec<String>,
}

impl FromHttpResponse for ListMetricStoresResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
