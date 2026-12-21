use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Update the billing metering mode of a logstore.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the logstore
    /// * `logstore_name` - The name of the logstore
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// client
    ///     .update_logstore_metering_mode("my-project", "my-logstore")
    ///     .metering_mode("ChargeByFunction")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_logstore_metering_mode(
        &self,
        project: impl AsRef<str>,
        logstore_name: impl AsRef<str>,
    ) -> UpdateLogstoreMeteringModeRequestBuilder {
        UpdateLogstoreMeteringModeRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/logstores/{}/meteringmode", logstore_name.as_ref()),
            handle: self.handle.clone(),
            metering_mode: None,
        }
    }
}

pub struct UpdateLogstoreMeteringModeRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
    metering_mode: Option<String>,
}

impl UpdateLogstoreMeteringModeRequestBuilder {
    /// Set the billing metering mode (required).
    ///
    /// # Arguments
    ///
    /// * `metering_mode` - Billing mode. Valid values:
    ///   - `ChargeByFunction`: Pay-by-feature mode
    ///   - `ChargeByDataIngest`: Pay-by-ingested-data mode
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

    pub(crate) fn build(self) -> BuildResult<UpdateLogstoreMeteringModeRequest> {
        check_required!(("metering_mode", self.metering_mode));
        Ok((
            self.handle,
            UpdateLogstoreMeteringModeRequest {
                project: self.project,
                path: self.path,
                metering_mode: self.metering_mode.unwrap(),
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct UpdateLogstoreMeteringModeRequest {
    #[serde(skip_serializing)]
    project: String,
    #[serde(skip_serializing)]
    path: String,
    #[serde(rename = "meteringMode")]
    metering_mode: String,
}

impl Request for UpdateLogstoreMeteringModeRequest {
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
