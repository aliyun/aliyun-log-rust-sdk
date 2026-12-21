use super::*;
use crate::{RequestError, RequestErrorKind, ResponseResult};
use getset::Getters;
use serde::{Deserialize, Deserializer, Serialize};

impl crate::client::Client {
    /// Get log distribution histograms from a logstore via the POST endpoint.
    ///
    /// This method queries the distribution of logs matching a search query over a time range
    /// in the specified logstore.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the logstore
    /// * `logstore` - The name of the logstore to query histograms from
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use chrono::Utc;
    ///
    /// let now = Utc::now().timestamp();
    /// let one_hour_ago = now - 3600;
    /// let resp = client.get_histograms("my-project", "my-logstore")
    ///     .from(one_hour_ago)
    ///     .to(now)
    ///     .query("level:ERROR")
    ///     .send()
    ///     .await?;
    ///
    /// if resp.get_body().is_complete() {
    ///     println!("Total matching logs: {}", resp.get_body().count());
    /// }
    ///
    /// for item in resp.get_body().histograms() {
    ///     println!("[{}, {}): {}", item.from(), item.to(), item.count());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_histograms(
        &self,
        project: impl AsRef<str>,
        logstore: impl AsRef<str>,
    ) -> GetHistogramsRequestBuilder {
        GetHistogramsRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/logstores/{}/histograms", logstore.as_ref()),
            handle: self.handle.clone(),
            from: None,
            to: None,
            from_ns_part: None,
            to_ns_part: None,
            topic: None,
            query: None,
            shard: None,
            accurate: None,
            interval: None,
            reverse: None,
        }
    }
}

pub struct GetHistogramsRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    from: Option<i64>,
    to: Option<i64>,
    from_ns_part: Option<u32>,
    to_ns_part: Option<u32>,
    topic: Option<String>,
    query: Option<String>,
    shard: Option<i32>,
    accurate: Option<bool>,
    interval: Option<i32>,
    reverse: Option<bool>,
}

impl GetHistogramsRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetHistogramsResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    /// Required, the start time of the query, in unix timestamp, in seconds, e.g., 1609459200.
    pub fn from(mut self, from: i64) -> Self {
        self.from = Some(from);
        self
    }

    /// Required, the end time of the query, in unix timestamp, in seconds, e.g., 1609459200.
    pub fn to(mut self, to: i64) -> Self {
        self.to = Some(to);
        self
    }

    /// Optional, the nano part of start time of the query, ranges from 0 to 999999999.
    pub fn from_ns_part(mut self, from_ns_part: u32) -> Self {
        self.from_ns_part = Some(from_ns_part);
        self
    }

    /// Optional, the nano part of end time of the query, ranges from 0 to 999999999.
    pub fn to_ns_part(mut self, to_ns_part: u32) -> Self {
        self.to_ns_part = Some(to_ns_part);
        self
    }

    /// Optional, the topic of the logs to query.
    pub fn topic<T: Into<String>>(mut self, topic: T) -> Self {
        self.topic = Some(topic.into());
        self
    }

    /// Optional, the search query string (search syntax only, SQL is not supported).
    pub fn query<T: Into<String>>(mut self, query: T) -> Self {
        self.query = Some(query.into());
        self
    }

    /// Optional, the shard ID to query histograms from.
    pub fn shard(mut self, shard: i32) -> Self {
        self.shard = Some(shard);
        self
    }

    /// Optional, whether to enable accurate time-range query mode.
    pub fn accurate(mut self, accurate: bool) -> Self {
        self.accurate = Some(accurate);
        self
    }

    /// Optional, the time interval in seconds for splitting histograms.
    pub fn interval(mut self, interval: i32) -> Self {
        self.interval = Some(interval);
        self
    }

    /// Optional, whether to return histograms in reverse time order.
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = Some(reverse);
        self
    }

    pub(crate) fn build(self) -> BuildResult<GetHistogramsRequest> {
        check_required!(("from", self.from), ("to", self.to));

        Ok((
            self.handle,
            GetHistogramsRequest {
                project: self.project,
                path: self.path,
                from: self.from.unwrap(),
                to: self.to.unwrap(),
                from_ns_part: self.from_ns_part,
                to_ns_part: self.to_ns_part,
                topic: self.topic,
                query: self.query,
                shard: self.shard,
                accurate: self.accurate,
                interval: self.interval,
                reverse: self.reverse,
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct GetHistogramsRequest {
    #[serde(skip_serializing)]
    project: String,
    #[serde(skip_serializing)]
    path: String,

    from: i64,
    to: i64,

    #[serde(rename = "fromNs", skip_serializing_if = "Option::is_none")]
    from_ns_part: Option<u32>,

    #[serde(rename = "toNs", skip_serializing_if = "Option::is_none")]
    to_ns_part: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    topic: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    shard: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    accurate: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    interval: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    reverse: Option<bool>,
}

impl Request for GetHistogramsRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = GetHistogramsResponse;

    fn project(&self) -> Option<&str> {
        Some(self.project.as_str())
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct GetHistogramsResponse {
    histograms: Vec<get_histograms_models::Histogram>,
    meta: get_histograms_models::GetHistogramsMeta,
}

impl GetHistogramsResponse {
    /// Returns true if the histogram query is complete.
    pub fn is_complete(&self) -> bool {
        self.meta().progress().eq_ignore_ascii_case("complete")
    }

    /// Returns the total number of matching logs across all sub-intervals.
    pub fn count(&self) -> i64 {
        *self.meta().count()
    }

    /// Returns the histogram sub-intervals.
    pub fn histograms(&self) -> &Vec<get_histograms_models::Histogram> {
        &self.histograms
    }

    /// Returns the histogram sub-intervals as mutable.
    pub fn histograms_mut(&mut self) -> &mut Vec<get_histograms_models::Histogram> {
        &mut self.histograms
    }

    /// Takes out the histogram sub-intervals from the response.
    pub fn take_histograms(self) -> Vec<get_histograms_models::Histogram> {
        self.histograms
    }

    /// Returns metadata for the histogram query.
    pub fn meta(&self) -> &get_histograms_models::GetHistogramsMeta {
        &self.meta
    }
}

impl FromHttpResponse for GetHistogramsResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}

pub mod get_histograms_models {
    use super::*;

    /// Histogram sub-interval entry.
    #[derive(Debug, Clone, Deserialize, Default, Getters)]
    #[getset(get = "pub")]
    pub struct Histogram {
        /// Sub-interval start time (Unix timestamp in seconds).
        from: i64,
        /// Sub-interval end time (Unix timestamp in seconds).
        to: i64,
        /// Number of matching logs in this sub-interval.
        count: i64,
        /// Query progress for this sub-interval (`Complete` or `Incomplete`).
        progress: String,
    }

    impl Histogram {
        /// Returns true if this sub-interval query is complete.
        pub fn is_complete(&self) -> bool {
            self.progress.eq_ignore_ascii_case("complete")
        }
    }

    /// Metadata returned by the POST GetHistograms endpoint.
    #[derive(Debug, Clone, Deserialize, Default, Getters)]
    #[getset(get = "pub")]
    pub struct GetHistogramsMeta {
        /// Total number of matching logs.
        count: i64,
        /// Overall query progress (`Complete` or `Incomplete`).
        progress: String,
        /// Number of bytes scanned when scan mode is used.
        #[serde(rename = "scanBytes")]
        scan_bytes: Option<i64>,
        /// Query mode indicator.
        mode: Option<i32>,
        /// Errors from individual stores when querying a StoreView.
        #[serde(rename = "storeViewErrors")]
        store_view_errors: Option<Vec<StoreViewError>>,
    }

    /// Per-store error returned when querying a StoreView histogram.
    #[derive(Debug, Clone, Default, Getters, PartialEq, Eq)]
    #[getset(get = "pub")]
    pub struct StoreViewError {
        /// Project name of the failing store.
        project_name: String,
        /// Logstore or MetricStore name.
        logstore: String,
        /// HTTP-style status code reported for the store.
        status: i32,
        /// Error message.
        message: String,
    }

    impl<'de> Deserialize<'de> for StoreViewError {
        fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            #[derive(Deserialize)]
            struct RawStoreViewError {
                project: Option<String>,
                #[serde(rename = "projectName")]
                project_name: Option<String>,
                logstore: String,
                status: i32,
                message: String,
            }

            let raw = RawStoreViewError::deserialize(deserializer)?;
            let project_name = raw
                .project_name
                .filter(|s| !s.is_empty())
                .or_else(|| raw.project.filter(|s| !s.is_empty()))
                .ok_or_else(|| serde::de::Error::missing_field("projectName"))?;
            Ok(Self {
                project_name,
                logstore: raw.logstore,
                status: raw.status,
                message: raw.message,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::Request;
    use crate::response::FromHttpResponse;
    use http::HeaderMap;

    fn test_client() -> Client {
        let config = Config::builder()
            .endpoint("cn-hangzhou.log.aliyuncs.com")
            .access_key("test-ak", "test-sk")
            .build()
            .unwrap();
        Client::from_config(config).unwrap()
    }

    fn json_body<R: Request>(req: &R) -> serde_json::Value {
        let raw = req.body().unwrap().unwrap();
        serde_json::from_slice(&raw).unwrap()
    }

    fn parse_response<T: FromHttpResponse>(payload: &'static [u8]) -> T {
        <T as FromHttpResponse>::try_from(bytes::Bytes::from_static(payload), &HeaderMap::new())
            .unwrap()
    }

    #[test]
    fn test_get_histograms_post_request_and_response() {
        let client = test_client();
        let (_, req) = client
            .get_histograms("my-proj", "my-logstore")
            .from(1700000000)
            .to(1700003600)
            .from_ns_part(10)
            .to_ns_part(20)
            .topic("app")
            .query("level:ERROR")
            .shard(1)
            .accurate(true)
            .interval(60)
            .reverse(false)
            .build()
            .unwrap();

        assert_eq!(GetHistogramsRequest::HTTP_METHOD, http::Method::POST);
        assert_eq!(GetHistogramsRequest::CONTENT_TYPE, Some(LOG_JSON));
        assert_eq!(req.project(), Some("my-proj"));
        assert_eq!(req.path(), "/logstores/my-logstore/histograms");
        assert_eq!(req.query_params(), None);

        let body = json_body(&req);
        assert_eq!(body["from"], 1700000000);
        assert_eq!(body["to"], 1700003600);
        assert_eq!(body["fromNs"], 10);
        assert_eq!(body["toNs"], 20);
        assert_eq!(body["topic"], "app");
        assert_eq!(body["query"], "level:ERROR");
        assert_eq!(body["shard"], 1);
        assert_eq!(body["accurate"], true);
        assert_eq!(body["interval"], 60);
        assert_eq!(body["reverse"], false);

        let err = client
            .get_histograms("my-proj", "my-logstore")
            .from(1700000000)
            .build()
            .err()
            .unwrap();
        assert!(err.to_string().contains("to"));

        let payload = br#"{
            "histograms": [
                {"from": 1700000000, "to": 1700001800, "count": 5, "progress": "Complete"},
                {"from": 1700001800, "to": 1700003600, "count": 7, "progress": "Incomplete"}
            ],
            "meta": {
                "count": 12,
                "progress": "Incomplete",
                "scanBytes": 2048,
                "mode": 2,
                "storeViewErrors": [
                    {"projectName": "other-proj", "logstore": "other-ls", "status": 400, "message": "bad query"}
                ]
            }
        }"#;
        let resp = parse_response::<GetHistogramsResponse>(payload);
        assert!(!resp.is_complete());
        assert_eq!(resp.count(), 12i64);
        assert_eq!(
            resp.histograms().iter().map(|h| *h.count()).sum::<i64>(),
            resp.count()
        );
        assert_eq!(resp.histograms().len(), 2);
        assert!(resp.histograms()[0].is_complete());
        assert!(!resp.histograms()[1].is_complete());
        assert_eq!(*resp.meta().scan_bytes(), Some(2048));
        assert_eq!(*resp.meta().mode(), Some(2));
        let errs = resp.meta().store_view_errors().as_ref().unwrap();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].project_name(), "other-proj");
        assert_eq!(*errs[0].status(), 400);
    }
}
