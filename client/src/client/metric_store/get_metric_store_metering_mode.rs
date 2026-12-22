use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get the billing metering mode of a MetricStore.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the MetricStore
    /// * `metric_store` - The name of the MetricStore
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_metric_store_metering_mode("my-project", "my-metric-store")
    ///     .send()
    ///     .await?;
    /// println!("Metering mode: {}", resp.get_body().metering_mode());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_metric_store_metering_mode(
        &self,
        project: impl AsRef<str>,
        metric_store: impl AsRef<str>,
    ) -> GetMetricStoreMeteringModeRequestBuilder {
        GetMetricStoreMeteringModeRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/metricstores/{}/meteringmode", metric_store.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetMetricStoreMeteringModeRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetMetricStoreMeteringModeRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetMetricStoreMeteringModeResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetMetricStoreMeteringModeRequest> {
        Ok((
            self.handle,
            GetMetricStoreMeteringModeRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetMetricStoreMeteringModeRequest {
    project: String,
    path: String,
}

impl Request for GetMetricStoreMeteringModeRequest {
    type ResponseBody = GetMetricStoreMeteringModeResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Billing metering mode of a MetricStore
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetMetricStoreMeteringModeResponse {
    /// Billing mode (`ChargeByFunction` or `ChargeByDataIngest`)
    #[serde(rename = "meteringMode")]
    metering_mode: String,
}

impl FromHttpResponse for GetMetricStoreMeteringModeResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
