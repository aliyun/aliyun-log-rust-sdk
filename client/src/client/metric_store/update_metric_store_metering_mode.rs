use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Update the billing metering mode of a MetricStore.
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
    /// client
    ///     .update_metric_store_metering_mode("my-project", "my-metric-store")
    ///     .metering_mode("ChargeByFunction")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_metric_store_metering_mode(
        &self,
        project: impl AsRef<str>,
        metric_store: impl AsRef<str>,
    ) -> UpdateMetricStoreMeteringModeRequestBuilder {
        UpdateMetricStoreMeteringModeRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/metricstores/{}/meteringmode", metric_store.as_ref()),
            handle: self.handle.clone(),
            metering_mode: None,
        }
    }
}

pub struct UpdateMetricStoreMeteringModeRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
    metering_mode: Option<String>,
}

impl UpdateMetricStoreMeteringModeRequestBuilder {
    /// Set the billing metering mode (required).
    ///
    /// Valid values: `"ChargeByFunction"` or `"ChargeByDataIngest"`.
    pub fn metering_mode(mut self, metering_mode: impl Into<String>) -> Self {
        self.metering_mode = Some(metering_mode.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<UpdateMetricStoreMeteringModeRequest> {
        check_required!(("metering_mode", self.metering_mode));
        Ok((
            self.handle,
            UpdateMetricStoreMeteringModeRequest {
                project: self.project,
                path: self.path,
                metering_mode: self.metering_mode.unwrap(),
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct UpdateMetricStoreMeteringModeRequest {
    #[serde(skip_serializing)]
    project: String,
    #[serde(skip_serializing)]
    path: String,
    #[serde(rename = "meteringMode")]
    metering_mode: String,
}

impl Request for UpdateMetricStoreMeteringModeRequest {
    type ResponseBody = ();
    const HTTP_METHOD: http::Method = http::Method::PUT;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
