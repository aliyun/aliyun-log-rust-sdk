use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::Deserialize;

impl crate::client::Client {
    /// Get the billing metering mode of a logstore.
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
    /// let resp = client
    ///     .get_logstore_metering_mode("my-project", "my-logstore")
    ///     .send()
    ///     .await?;
    /// println!("Metering mode: {}", resp.get_body().metering_mode());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_logstore_metering_mode(
        &self,
        project: impl AsRef<str>,
        logstore_name: impl AsRef<str>,
    ) -> GetLogstoreMeteringModeRequestBuilder {
        GetLogstoreMeteringModeRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/logstores/{}/meteringmode", logstore_name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetLogstoreMeteringModeRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetLogstoreMeteringModeRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetLogstoreMeteringModeResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetLogstoreMeteringModeRequest> {
        Ok((
            self.handle,
            GetLogstoreMeteringModeRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetLogstoreMeteringModeRequest {
    project: String,
    path: String,
}

impl Request for GetLogstoreMeteringModeRequest {
    type ResponseBody = GetLogstoreMeteringModeResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Billing metering mode of a logstore
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetLogstoreMeteringModeResponse {
    /// Billing mode (`ChargeByFunction` or `ChargeByDataIngest`)
    #[serde(rename = "meteringMode")]
    metering_mode: String,
}

impl FromHttpResponse for GetLogstoreMeteringModeResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
