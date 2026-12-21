use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::{de, Deserialize, Deserializer};

impl crate::client::Client {
    /// Get the server timestamp corresponding to a cursor position in a shard.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the logstore
    /// * `logstore` - The name of the logstore containing the shard
    /// * `shard_id` - The ID of the shard
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use aliyun_log_rust_sdk::get_cursor_models::CursorPos;
    ///
    /// let shard_id = 0;
    /// let cursor_resp = client
    ///     .get_cursor("my-project", "my-logstore", shard_id)
    ///     .cursor_pos(CursorPos::Begin)
    ///     .send()
    ///     .await?;
    /// let cursor = cursor_resp.get_body().cursor();
    ///
    /// let resp = client
    ///     .get_cursor_time("my-project", "my-logstore", shard_id)
    ///     .cursor(cursor)
    ///     .send()
    ///     .await?;
    /// println!("Cursor server time: {}", resp.get_body().cursor_time());
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_cursor_time(
        &self,
        project: impl AsRef<str>,
        logstore: impl AsRef<str>,
        shard_id: i32,
    ) -> GetCursorTimeRequestBuilder {
        GetCursorTimeRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/logstores/{}/shards/{}", logstore.as_ref(), shard_id),
            handle: self.handle.clone(),
            cursor: None,
        }
    }
}

pub struct GetCursorTimeRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    cursor: Option<String>,
}

impl GetCursorTimeRequestBuilder {
    /// Required, the cursor to query the server timestamp for.
    pub fn cursor<T: Into<String>>(mut self, cursor: T) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetCursorTimeResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetCursorTimeRequest> {
        check_required!(("cursor", self.cursor));
        Ok((
            self.handle,
            GetCursorTimeRequest {
                project: self.project,
                path: self.path,
                cursor: self.cursor.unwrap(),
            },
        ))
    }
}

pub(crate) struct GetCursorTimeRequest {
    project: String,
    path: String,
    cursor: String,
}

impl Request for GetCursorTimeRequest {
    type ResponseBody = GetCursorTimeResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        Some(vec![
            ("type".to_string(), "cursor_time".to_string()),
            ("cursor".to_string(), self.cursor.clone()),
        ])
    }
}

#[derive(Debug, Default, Deserialize, Getters)]
#[getset(get = "pub")]
pub struct GetCursorTimeResponse {
    /// Server timestamp (Unix timestamp in seconds) corresponding to the cursor.
    #[serde(rename = "cursor_time", deserialize_with = "deserialize_cursor_time")]
    cursor_time: i64,
}

fn deserialize_cursor_time<'de, D>(deserializer: D) -> std::result::Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    struct CursorTimeVisitor;

    impl<'de> de::Visitor<'de> for CursorTimeVisitor {
        type Value = i64;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("an integer or numeric string representing a Unix timestamp")
        }

        fn visit_i64<E>(self, value: i64) -> std::result::Result<Self::Value, E> {
            Ok(value)
        }

        fn visit_u64<E>(self, value: u64) -> std::result::Result<Self::Value, E>
        where
            E: de::Error,
        {
            i64::try_from(value).map_err(|_| E::custom("cursor_time integer overflow"))
        }

        fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
        where
            E: de::Error,
        {
            value
                .parse::<i64>()
                .map_err(|_| E::custom(format!("invalid cursor_time string: {value}")))
        }
    }

    deserializer.deserialize_any(CursorTimeVisitor)
}

impl FromHttpResponse for GetCursorTimeResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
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

    fn parse_response<T: FromHttpResponse>(payload: &'static [u8]) -> T {
        <T as FromHttpResponse>::try_from(bytes::Bytes::from_static(payload), &HeaderMap::new())
            .unwrap()
    }

    #[test]
    fn test_get_cursor_time_request_and_response() {
        let client = test_client();
        let (_, req) = client
            .get_cursor_time("my-proj", "my-logstore", 2)
            .cursor("MTczNzY2OTAzNjAxNzIxODQ1NA==")
            .build()
            .unwrap();

        assert_eq!(GetCursorTimeRequest::HTTP_METHOD, http::Method::GET);
        assert_eq!(req.project(), Some("my-proj"));
        assert_eq!(req.path(), "/logstores/my-logstore/shards/2");
        assert_eq!(
            req.query_params(),
            Some(vec![
                ("type".to_string(), "cursor_time".to_string()),
                (
                    "cursor".to_string(),
                    "MTczNzY2OTAzNjAxNzIxODQ1NA==".to_string()
                ),
            ])
        );

        let err = client
            .get_cursor_time("my-proj", "my-logstore", 2)
            .build()
            .err()
            .unwrap();
        assert!(err.to_string().contains("cursor"));

        let resp_int = parse_response::<GetCursorTimeResponse>(br#"{"cursor_time": 1554260243}"#);
        assert_eq!(*resp_int.cursor_time(), 1554260243);

        let resp_str = parse_response::<GetCursorTimeResponse>(br#"{"cursor_time": "1554260244"}"#);
        assert_eq!(*resp_str.cursor_time(), 1554260244);
    }
}
