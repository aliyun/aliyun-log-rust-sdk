use std::time::Duration;

use crate::config::Config;
use crate::utils::ValueGetter;
use crate::{
    common::*, CompressionError, ConfigError, DecompressionError, RequestError, RequestErrorKind,
    ResponseError, ResponseErrorKind, ResponseResult,
};
use aliyun_log_sdk_sign::sign_v1;
use http::header::USER_AGENT;
use http::HeaderMap;

use log::debug;

use tokio::time::sleep;

use crate::{
    compress::{compress, decompress, CompressType},
    error::{Error, Result},
};
mod consumer_group;
pub use consumer_group::*;

mod project;
pub use project::*;

mod logstore;
pub use logstore::*;

mod index;
pub use index::*;

mod shard;
pub use shard::*;

mod sql_instance;
pub use sql_instance::*;

mod logtail_pipeline_config;
pub use logtail_pipeline_config::*;

mod store_view;
pub use store_view::*;

mod metric_store;
pub use metric_store::*;

mod machine_group;
pub use machine_group::*;

pub(crate) use crate::macros::*;

mod pull_logs;
pub use pull_logs::*;
mod pull_logs_raw;
pub use pull_logs_raw::*;
mod put_logs;
pub use put_logs::*;
mod get_cursor;
pub use get_cursor::*;
mod get_cursor_time;
pub use get_cursor_time::*;
mod list_shards;
pub use list_shards::*;
mod get_logs;
use crate::request::Request;
use crate::response::{DecompressedResponse, FromHttpResponse, Response};
#[cfg(test)]
mod credentials_tests;
pub use get_logs::*;
mod get_histograms;
pub use get_histograms::*;
mod put_logs_raw;
pub use put_logs_raw::*;

/// Aliyun Log Service client
///
/// # Examples
///
/// A simple example of creating a new client:
/// ```
/// # async fn wrapper() -> aliyun_log_rust_sdk::Result<()> {
/// use aliyun_log_rust_sdk::{Client, Config, FromConfig};
/// let config = Config::builder()
///     .endpoint("cn-hangzhou.log.aliyuncs.com")
///     .access_key("access_key_id", "access_key_secret")
///     .build()?;
/// let client = Client::from_config(config)?;
/// # Ok(())
/// # }
/// ```
///
/// Example of creating a new client with security token and request_timeout:
/// ```
/// # async fn wrapper() -> aliyun_log_rust_sdk::Result<()> {
/// use aliyun_log_rust_sdk::{Client, Config, FromConfig};
/// let config = Config::builder()
///     .endpoint("cn-hangzhou.log.aliyuncs.com")
///     .sts("access_key_id", "access_key_secret", "security_token")
///     .request_timeout(std::time::Duration::from_secs(60))
///     .build()?;
/// let client = Client::from_config(config)?;
/// # Ok(())
/// # }
/// ```
///
/// Use a credentials provider for automatically refreshed ECS role credentials:
///
/// ```
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use aliyun_log_rust_sdk::{ecs_ram_role_credentials_provider, Client, Config, FromConfig};
///
/// let config = Config::builder()
///     .endpoint("cn-hangzhou.log.aliyuncs.com")
///     .credentials_provider(ecs_ram_role_credentials_provider("my-ecs-role")?)
///     .build()?;
/// let client = Client::from_config(config)?;
/// # Ok(())
/// # }
/// ```
///
/// The role must be attached to the ECS instance, have the required SLS permissions,
/// and support normal metadata access. See [`crate::ecs_ram_role_credentials_provider`]
/// for prerequisites. [`crate::static_credentials_provider`] creates fixed providers;
/// implement [`crate::CredentialsProvider`] to use your own credentials source.
///
/// For more configuration options, see [`ConfigBuilder`](crate::config::ConfigBuilder).
pub struct Client {
    handle: HandleRef,
}

pub(crate) struct Handle {
    config: Config,
    http_client: reqwest::Client,
}

pub(crate) type HandleRef = std::sync::Arc<Handle>;

pub(crate) type BuildResult<T> = std::result::Result<(HandleRef, T), RequestError>;

pub trait FromConfig: Sized {
    fn from_config(config: Config) -> Result<Self, ConfigError>;
}

impl FromConfig for Client {
    fn from_config(config: Config) -> Result<Self, ConfigError> {
        let http_client = reqwest::Client::builder()
            .connect_timeout(config.connection_timeout)
            .timeout(config.request_timeout)
            .pool_idle_timeout(DEFAULT_POOL_IDLE_TIMEOUT)
            .build()?;
        let handle = HandleRef::new(Handle {
            config,
            http_client,
        });
        Ok(Self { handle })
    }
}

impl Handle {
    pub(crate) async fn send<R>(&self, request: R) -> Result<Response<R::ResponseBody>>
    where
        R: Request,
    {
        let path = request.path();
        let host = self.build_host(request.project());
        let query_params = request.query_params();
        let method = R::HTTP_METHOD;
        let mut headers = request.headers();
        if let Some(content_type) = R::CONTENT_TYPE {
            headers.insert(http::header::CONTENT_TYPE, content_type);
        }

        let body = self.get_request_body(&request, &mut headers)?;
        if !headers.contains_key(LOG_BODY_RAW_SIZE) {
            let body_len = match body {
                None => 0,
                Some(ref b) => b.len(),
            };

            headers.insert(
                LOG_BODY_RAW_SIZE,
                body_len
                    .to_string()
                    .parse()
                    .expect("fail to inser bodyRawSize into header"),
            );
        }

        let resp = self
            .send_http(method, host, path, query_params, body, headers)
            .await?;

        let resp_bytes: bytes::Bytes = resp.decompressed.into();
        let resp_body = <R::ResponseBody as FromHttpResponse>::try_from(resp_bytes, &resp.headers)?;
        Ok(Response {
            body: resp_body,
            headers: resp.headers,
            status: resp.status,
        })
    }

    fn get_request_body<R>(
        &self,
        request: &R,
        headers: &mut http::HeaderMap,
    ) -> Result<Option<bytes::Bytes>>
    where
        R: Request,
    {
        let body = request.body()?;
        if body.is_none() {
            return Ok(None);
        }
        if R::COMPRESS_TYPE.is_none() {
            return Ok(body);
        }
        let compressed = self
            .do_compress(&R::COMPRESS_TYPE.unwrap(), body.unwrap(), headers)
            .map_err(RequestErrorKind::from)
            .map_err(RequestError::from)?;

        Ok(Some(compressed.into()))
    }

    async fn send_http(
        &self,
        method: http::Method,
        host: impl AsRef<str>,
        path: impl AsRef<str>,
        query_params: Option<Vec<(String, String)>>,
        body: Option<bytes::Bytes>,
        mut headers: http::HeaderMap,
    ) -> Result<DecompressedResponse> {
        if !headers.contains_key(USER_AGENT) {
            headers.insert(USER_AGENT, self.config.user_agent.clone());
        }

        // prepare http request parameters
        let url = self.build_url(host.as_ref(), path.as_ref(), &query_params)?;

        let query_params: aliyun_log_sdk_sign::QueryParams<'_> =
            query_params.unwrap_or_default().into();

        for i in 0..=self.config.max_retry {
            // Acquire one complete snapshot and sign immediately before each HTTP attempt.
            let credentials = self.config.credentials.get().await?;
            let mut signed_headers = headers.clone();
            signed_headers.remove(http::header::AUTHORIZATION);
            signed_headers.remove("x-acs-security-token");
            sign_v1(
                credentials.access_key_id(),
                credentials.access_key_secret(),
                credentials.security_token(),
                method.clone(),
                path.as_ref(),
                &mut signed_headers,
                query_params.clone(),
                body.as_deref(),
            )
            .map_err(RequestErrorKind::from)
            .map_err(RequestError::from)?;

            // here body.clone() is O(1), no underlying data is copied
            match self
                .send_signed_http(&method, &url, &signed_headers, body.clone())
                .await
            {
                Ok(resp) => {
                    return Ok(resp);
                }
                Err(err) => {
                    debug!("fail to send on {} err: {:?}", i, err.to_string());
                    if !self.should_retry(&err) || i >= self.config.max_retry {
                        return Err(err);
                    }
                }
            }

            let backoff = exponential_backoff(
                self.config.base_retry_backoff,
                i,
                self.config.max_retry_backoff,
            );
            sleep(backoff).await;
        }
        Err(Error::Other(anyhow::anyhow!(
            "unreachable, this is a bug, please open an issue to report it."
        )))
    }

    async fn send_signed_http(
        &self,
        method: &http::Method,
        url: &url::Url,
        headers: &HeaderMap,
        body: Option<bytes::Bytes>,
    ) -> Result<DecompressedResponse> {
        let req = match *method {
            http::Method::POST => self.http_client.post(url.clone()),
            http::Method::GET => self.http_client.get(url.clone()),
            http::Method::PUT => self.http_client.put(url.clone()),
            http::Method::DELETE => self.http_client.delete(url.clone()),
            _ => {
                return Err(Error::Other(anyhow::anyhow!("Unsupported HTTP method: {method:?}, this is a bug, please open an issue to report it.")));
            }
        };

        let req = match body {
            Some(b) => req.body(b).headers(headers.clone()),
            None => req.headers(headers.clone()),
        };
        self.send_reqwest(req.build()?).await
    }

    async fn send_reqwest(&self, request: reqwest::Request) -> Result<DecompressedResponse> {
        let response = self.http_client.execute(request).await?;
        let status = response.status();
        match status {
            http::status::StatusCode::OK => {
                let resp_headers = response.headers().to_owned();
                let resp_body = response.bytes().await?;
                let decompressed = self.do_decompress(resp_body, &resp_headers)?;
                Ok(DecompressedResponse {
                    headers: resp_headers,
                    status,
                    decompressed,
                })
            }
            _ => {
                let request_id = response.headers().get_str(LOG_REQUEST_ID);
                let resp_body = response.bytes().await?;
                Err(Error::server_error(status, request_id, resp_body))
            }
        }
    }

    fn should_retry(&self, err: &Error) -> bool {
        match err {
            Error::Network(_) => true,
            Error::Server { http_status, .. } => *http_status >= 500 && *http_status <= 503,
            Error::ResponseParse(resp_err) => resp_err
                .http_status()
                .is_some_and(|status| (500..=503).contains(&status)),
            _ => false,
        }
    }

    fn build_host(&self, project: Option<&str>) -> String {
        match project {
            Some(project) => format!(
                "{}{}.{}",
                self.config.endpoint.scheme, project, self.config.endpoint.domain
            ),
            None => format!(
                "{}{}",
                self.config.endpoint.scheme, self.config.endpoint.domain
            ),
        }
    }

    fn build_url(
        &self,
        host: &str,
        path: &str,
        query_params: &Option<Vec<(String, String)>>,
    ) -> Result<url::Url, ConfigError> {
        let result = match query_params {
            Some(query_params) if query_params.is_empty() => {
                url::Url::parse(&format!("{host}{path}"))
            }
            None => url::Url::parse(&format!("{host}{path}")),
            Some(query_params) => {
                url::Url::parse_with_params(&format!("{host}{path}"), query_params)
            }
        };
        Ok(result?)
    }

    fn do_compress(
        &self,
        compress_type: &CompressType,
        body: impl AsRef<[u8]>,
        headers: &mut http::HeaderMap,
    ) -> std::result::Result<Vec<u8>, CompressionError> {
        let body = body.as_ref();
        let body_raw_size = body.len();
        headers.insert(
            LOG_BODY_RAW_SIZE,
            body_raw_size
                .to_string()
                .parse()
                .expect("fail to insert bodyRawSize into header"),
        );
        headers.insert(
            LOG_COMPRESS_TYPE,
            compress_type
                .to_string()
                .parse()
                .expect("fail to insert compressType into header"),
        );

        compress(body, compress_type)
    }

    fn do_decompress(
        &self,
        body: impl Into<Vec<u8>>,
        headers: &http::HeaderMap,
    ) -> ResponseResult<Vec<u8>> {
        let compress_type = headers.get_str_or_default(&LOG_COMPRESS_TYPE, "");
        if compress_type.is_empty() {
            return Ok(body.into());
        }
        let request_id = headers.get_str(LOG_REQUEST_ID);

        let raw_size_value = headers.get(&LOG_BODY_RAW_SIZE).ok_or_else(|| {
            ResponseError::from(ResponseErrorKind::MissingHeader {
                header: "x-log-bodyrawsize",
                request_id: request_id.clone(),
            })
        })?;
        let raw_size = raw_size_value
            .to_str()
            .ok()
            .and_then(|value| value.trim().parse::<usize>().ok())
            .ok_or_else(|| {
                ResponseError::from(ResponseErrorKind::InvalidHeader {
                    header: "x-log-bodyrawsize",
                    request_id: request_id.clone(),
                })
            })?;
        let max_raw_size = MAX_DECOMPRESSED_BODY_SIZE.min(i32::MAX as usize);
        if raw_size > max_raw_size {
            return Err(ResponseErrorKind::InvalidHeader {
                header: "x-log-bodyrawsize",
                request_id,
            }
            .into());
        }
        if raw_size == 0 {
            // SLS may return a non-empty compression sentinel for an empty
            // result; treat raw size zero as empty.
            return Ok(Vec::new());
        }

        let decompressed = decompress(body.into(), &compress_type, raw_size).map_err(|source| {
            ResponseError::from(ResponseErrorKind::Decompression {
                source,
                compress_type: compress_type.clone(),
                request_id: request_id.clone(),
            })
        })?;
        if decompressed.len() != raw_size {
            return Err(ResponseErrorKind::Decompression {
                source: DecompressionError::Other(anyhow::anyhow!(
                    "decompressed size {} does not match x-log-bodyrawsize {}",
                    decompressed.len(),
                    raw_size
                )),
                compress_type,
                request_id,
            }
            .into());
        }
        Ok(decompressed)
    }
}

fn exponential_backoff(base_delay: Duration, retry_count: u32, max_delay: Duration) -> Duration {
    let multiplier = 1u32.checked_shl(retry_count).unwrap_or(u32::MAX);
    let exp_delay = base_delay.checked_mul(multiplier).unwrap_or(max_delay);
    std::cmp::min(exp_delay, max_delay)
}

const DEFAULT_POOL_IDLE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(55);
const MAX_DECOMPRESSED_BODY_SIZE: usize = 512 * 1024 * 1024;

pub type BoxFuture<T> =
    ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = T> + ::std::marker::Send>>;

pub type ResponseResultBoxFuture<B> = BoxFuture<Result<Response<B>, Error>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_builds_with_http_and_https_endpoints() {
        for endpoint in [
            "http://cn-hangzhou.log.aliyuncs.com",
            "https://cn-hangzhou.log.aliyuncs.com",
        ] {
            let config = Config::builder()
                .endpoint(endpoint)
                .access_key("test-ak", "test-sk")
                .build()
                .unwrap();
            let _client = Client::from_config(config).unwrap();
        }
    }

    fn test_client() -> Client {
        let config = Config::builder()
            .endpoint("http://localhost")
            .access_key("test-ak", "test-sk")
            .build()
            .unwrap();
        Client::from_config(config).unwrap()
    }

    #[test]
    fn should_retry_non_json_500_to_503_responses_only() {
        let client = test_client();

        for status in [
            http::StatusCode::INTERNAL_SERVER_ERROR,
            http::StatusCode::BAD_GATEWAY,
            http::StatusCode::SERVICE_UNAVAILABLE,
        ] {
            let err = Error::server_error(status, None, bytes::Bytes::from_static(b"<html>"));
            assert!(
                client.handle.should_retry(&err),
                "expected retry for {status}"
            );
        }

        for status in [
            http::StatusCode::BAD_REQUEST,
            http::StatusCode::NOT_FOUND,
            http::StatusCode::GATEWAY_TIMEOUT,
        ] {
            let err = Error::server_error(status, None, bytes::Bytes::from_static(b"<html>"));
            assert!(
                !client.handle.should_retry(&err),
                "expected no retry for {status}"
            );
        }

        let decode_200_err = Error::ResponseParse(
            parse_json_response::<serde_json::Value>(b"not-json", &HeaderMap::new()).unwrap_err(),
        );
        assert!(!client.handle.should_retry(&decode_200_err));
    }

    async fn spawn_sequence_server(
        responses: Vec<(&'static str, &'static [u8])>,
    ) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            for (status_line, body) in responses {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buf = vec![0u8; 4096];
                let _ = stream.read(&mut buf).await.unwrap();
                let header = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(header.as_bytes()).await.unwrap();
                stream.write_all(body).await.unwrap();
            }
        });
        (addr, task)
    }

    #[tokio::test]
    async fn retries_html_503_and_preserves_non_json_error_details() {
        let (addr, server) = spawn_sequence_server(vec![
            ("503 Service Unavailable", b"<html>busy</html>"),
            ("200 OK", b"ok"),
        ])
        .await;
        let mut config = Config::builder()
            .endpoint(format!("http://{addr}"))
            .access_key("id", "secret")
            .max_retry(1)
            .build()
            .unwrap();
        config.base_retry_backoff = Duration::ZERO;
        let client = Client::from_config(config).unwrap();
        let resp = client
            .handle
            .send_http(
                http::Method::GET,
                format!("http://{addr}"),
                "/",
                None,
                None,
                HeaderMap::new(),
            )
            .await
            .unwrap();
        assert_eq!(resp.decompressed, b"ok");
        server.await.unwrap();

        for (status_line, expected_status, body) in [
            ("502 Bad Gateway", 502, &b"<html>bad gateway</html>"[..]),
            ("503 Service Unavailable", 503, &b""[..]),
        ] {
            let (addr, server) = spawn_sequence_server(vec![(status_line, body)]).await;
            let config = Config::builder()
                .endpoint(format!("http://{addr}"))
                .access_key("id", "secret")
                .max_retry(0)
                .build()
                .unwrap();
            let client = Client::from_config(config).unwrap();
            let err = match client
                .handle
                .send_http(
                    http::Method::GET,
                    format!("http://{addr}"),
                    "/",
                    None,
                    None,
                    HeaderMap::new(),
                )
                .await
            {
                Err(err) => err,
                Ok(_) => panic!("expected error for {status_line}"),
            };
            server.await.unwrap();
            match err {
                Error::ResponseParse(resp_err) => {
                    assert_eq!(resp_err.http_status(), Some(expected_status));
                    assert_eq!(resp_err.raw_body(), Some(body));
                }
                other => panic!("expected ResponseParse, got {other:?}"),
            }
        }
    }

    #[test]
    fn decompress_passes_through_without_compress_type() {
        let client = test_client();
        let headers = HeaderMap::new();
        assert_eq!(
            client
                .handle
                .do_decompress(b"plain".to_vec(), &headers)
                .unwrap(),
            b"plain"
        );
    }

    #[test]
    fn decompress_rejects_invalid_compression_headers_and_oversized_body() {
        let client = test_client();

        // Missing x-log-bodyrawsize
        let mut headers = HeaderMap::new();
        headers.insert(LOG_COMPRESS_TYPE, http::HeaderValue::from_static("lz4"));
        headers.insert(
            LOG_REQUEST_ID,
            http::HeaderValue::from_static("req-missing"),
        );
        let err = client
            .handle
            .do_decompress(vec![1, 2, 3], &headers)
            .unwrap_err();
        assert_eq!(err.request_id(), Some("req-missing"));
        assert!(err
            .to_string()
            .contains("Missing response header x-log-bodyrawsize"));

        // Invalid x-log-bodyrawsize values
        for raw in ["abc", "", "-1"] {
            let mut headers = HeaderMap::new();
            headers.insert(LOG_COMPRESS_TYPE, http::HeaderValue::from_static("lz4"));
            headers.insert(LOG_BODY_RAW_SIZE, http::HeaderValue::from_str(raw).unwrap());
            headers.insert(
                LOG_REQUEST_ID,
                http::HeaderValue::from_static("req-invalid"),
            );
            let err = client
                .handle
                .do_decompress(vec![1, 2, 3], &headers)
                .unwrap_err();
            assert_eq!(err.request_id(), Some("req-invalid"));
            assert!(
                err.to_string()
                    .contains("Response header x-log-bodyrawsize is invalid"),
                "unexpected error for x-log-bodyrawsize={raw:?}: {err}"
            );
        }

        // Non-ASCII x-log-bodyrawsize
        let mut headers = HeaderMap::new();
        headers.insert(LOG_COMPRESS_TYPE, http::HeaderValue::from_static("lz4"));
        headers.insert(
            LOG_BODY_RAW_SIZE,
            http::HeaderValue::from_bytes(&[0xff]).unwrap(),
        );
        let err = client
            .handle
            .do_decompress(vec![1, 2, 3], &headers)
            .unwrap_err();
        assert_eq!(err.request_id(), None);
        assert!(err
            .to_string()
            .contains("Response header x-log-bodyrawsize is invalid"));

        // Oversized x-log-bodyrawsize rejected without allocating
        let mut headers = HeaderMap::new();
        headers.insert(LOG_COMPRESS_TYPE, http::HeaderValue::from_static("lz4"));
        headers.insert(
            LOG_BODY_RAW_SIZE,
            http::HeaderValue::from_str(&(MAX_DECOMPRESSED_BODY_SIZE + 1).to_string()).unwrap(),
        );
        headers.insert(LOG_REQUEST_ID, http::HeaderValue::from_static("req-large"));
        let err = client
            .handle
            .do_decompress(vec![1, 2, 3], &headers)
            .unwrap_err();
        assert_eq!(err.request_id(), Some("req-large"));
        assert!(err
            .to_string()
            .contains("Response header x-log-bodyrawsize is invalid"));
    }

    #[test]
    fn decompress_handles_zero_sentinel_and_checks_exact_size() {
        let client = test_client();

        // Zero raw size with empty or non-empty sentinel body returns empty Vec.
        let mut headers = HeaderMap::new();
        headers.insert(LOG_COMPRESS_TYPE, http::HeaderValue::from_static("lz4"));
        headers.insert(LOG_BODY_RAW_SIZE, http::HeaderValue::from_static("0"));
        assert!(client
            .handle
            .do_decompress(Vec::new(), &headers)
            .unwrap()
            .is_empty());
        assert!(client
            .handle
            .do_decompress(vec![1], &headers)
            .unwrap()
            .is_empty());

        // Valid LZ4 body with exact raw size succeeds.
        let payload = b"hello aliyun log service";
        let compressed = compress(payload, &CompressType::Lz4).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(LOG_COMPRESS_TYPE, http::HeaderValue::from_static("lz4"));
        headers.insert(
            LOG_BODY_RAW_SIZE,
            http::HeaderValue::from_str(&format!(" {} ", payload.len())).unwrap(),
        );
        assert_eq!(
            client
                .handle
                .do_decompress(compressed.clone(), &headers)
                .unwrap(),
            payload
        );

        // Wrong larger raw size returns a Decompression error.
        headers.insert(
            LOG_BODY_RAW_SIZE,
            http::HeaderValue::from_str(&(payload.len() + 10).to_string()).unwrap(),
        );
        headers.insert(
            LOG_REQUEST_ID,
            http::HeaderValue::from_static("req-mismatch"),
        );
        let err = client
            .handle
            .do_decompress(compressed, &headers)
            .unwrap_err();
        assert_eq!(err.request_id(), Some("req-mismatch"));
        assert!(err.to_string().contains("Failed to decompress"));
    }
}
