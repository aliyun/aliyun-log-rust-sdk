use serde::Deserialize;

pub type Result<T, E = crate::Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Credentials could not be fetched and no previously fetched credentials exist.
    #[error("Credentials error: {0}")]
    Credentials(#[from] crate::CredentialsError),

    /// This error is caused by invalid configuration for the client, such as invalid endpoint, invalid access key, etc.
    #[error("Config error: {0}")]
    InvalidConfig(#[from] ConfigError),

    /// The request is invalid and thus will not be sent to the server, this may be caused by missing required
    /// parameters, invalid parameters, etc.
    #[error("Invalid request: {0}")]
    RequestPreparation(#[from] RequestError),

    /// The response from server is invalid, which can not be parsed correctly, this may be caused by
    /// network error, server error, or other reasons.
    #[error("Invalid response from server: {0}")]
    ResponseParse(#[from] ResponseError),

    /// This error is caused by network error, such as connection timeout, DNS resolution error, etc.
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    /// The server returns an error response with error code and message.
    #[error("Server error: code={error_code}, message={error_message}, httpStatus={http_status}, requestId={request_id:?}")]
    Server {
        error_code: String,
        error_message: String,
        http_status: u32,
        request_id: Option<String>,
    },

    #[error("Other error: {0}")]
    Other(anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    #[error("Invalid endpoint: {0}")]
    InvalidEndpoint(String),

    #[error("Invalid access key")]
    InvalidAccessKey,

    #[error("Invalid client configuration: {0}")]
    InvalidClientConfig(#[source] anyhow::Error),

    #[error("Invalid url: {0}")]
    InvalidUrl(#[from] url::ParseError),

    #[error("Invalid client config: {0}")]
    ClientBuilder(#[from] reqwest::Error),

    #[error("Invalid configuration: {0}")]
    Other(#[from] anyhow::Error),
}

#[derive(thiserror::Error, Debug)]
#[error(transparent)]
pub struct RequestError(#[from] RequestErrorKind);

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum RequestErrorKind {
    #[error("Missing required parameter: {0}")]
    MissingRequiredParameter(String),

    #[error("Failed to compress data: {0}")]
    Compression(#[from] CompressionError),

    #[error("Failed to encode request to JSON: {0}")]
    JsonEncode(#[from] serde_json::Error),

    #[error("Failed to serialize protobuf: {0}")]
    ProtobufSerialize(#[from] aliyun_log_sdk_protobuf::Error),

    #[error("Signature error: {0}")]
    Signature(#[from] aliyun_log_sdk_sign::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CompressionError {
    #[error("{0}")]
    Lz4(#[from] std::io::Error),

    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum DecompressionError {
    #[error("{0}")]
    Lz4(#[from] std::io::Error),

    #[error("Unsupported compress type: {0}")]
    UnsupportedCompressType(String),

    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

const MAX_DISPLAY_BODY_BYTES: usize = 512;

fn format_raw_body(raw_body: &[u8]) -> String {
    if raw_body.len() <= MAX_DISPLAY_BODY_BYTES {
        format!("{:?}", String::from_utf8_lossy(raw_body))
    } else {
        format!(
            "{:?}... (truncated, {} bytes total)",
            String::from_utf8_lossy(&raw_body[..MAX_DISPLAY_BODY_BYTES]),
            raw_body.len()
        )
    }
}

#[derive(thiserror::Error, Debug)]
#[error(transparent)]
pub struct ResponseError(#[from] ResponseErrorKind);

impl ResponseError {
    /// Returns the raw response body when JSON decoding failed.
    pub fn raw_body(&self) -> Option<&[u8]> {
        match &self.0 {
            ResponseErrorKind::JsonDecode { raw_body, .. } => Some(raw_body.as_ref()),
            _ => None,
        }
    }

    /// Returns the HTTP status code when the server returned a non-JSON error response.
    pub fn http_status(&self) -> Option<u32> {
        match &self.0 {
            ResponseErrorKind::JsonDecode { http_status, .. } => *http_status,
            _ => None,
        }
    }

    /// Returns the SLS request ID if present in the response headers.
    pub fn request_id(&self) -> Option<&str> {
        match &self.0 {
            ResponseErrorKind::Decompression { request_id, .. }
            | ResponseErrorKind::JsonDecode { request_id, .. }
            | ResponseErrorKind::ProtobufDeserialize { request_id, .. }
            | ResponseErrorKind::MissingHeader { request_id, .. }
            | ResponseErrorKind::InvalidHeader { request_id, .. } => request_id.as_deref(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ResponseErrorKind {
    #[error(
        "Failed to decompress: {source}, compress_type={compress_type}, request_id={request_id:?}"
    )]
    Decompression {
        #[source]
        source: DecompressionError,
        compress_type: String,
        request_id: Option<String>,
    },

    #[error(
        "Failed to decode JSON response: {source}, http_status={http_status:?}, request_id={request_id:?}, raw_body={}",
        format_raw_body(raw_body)
    )]
    JsonDecode {
        #[source]
        source: serde_json::Error,
        http_status: Option<u32>,
        request_id: Option<String>,
        raw_body: bytes::Bytes,
    },

    #[error("Failed to deserialize protobuf: {source}, request_id={request_id:?}")]
    ProtobufDeserialize {
        #[source]
        source: aliyun_log_sdk_protobuf::Error,
        request_id: Option<String>,
    },

    #[error("Missing response header {header}, request_id={request_id:?}")]
    MissingHeader {
        header: &'static str,
        request_id: Option<String>,
    },

    #[error("Response header {header} is invalid, request_id={request_id:?}")]
    InvalidHeader {
        header: &'static str,
        request_id: Option<String>,
    },
}

pub(crate) type ResponseResult<T> = std::result::Result<T, ResponseError>;

impl Error {
    pub(crate) fn server_error(
        status: http::StatusCode,
        request_id: Option<String>,
        body: bytes::Bytes,
    ) -> Self {
        let result: std::result::Result<ServerError, serde_json::Error> =
            serde_json::from_slice(&body);
        match result {
            Ok(server_error) => Error::Server {
                error_code: server_error.error_code,
                error_message: server_error.error_message,
                http_status: status.as_u16() as u32,
                request_id,
            },
            Err(err) => ResponseError(ResponseErrorKind::JsonDecode {
                source: err,
                http_status: Some(status.as_u16() as u32),
                request_id,
                raw_body: body,
            })
            .into(),
        }
    }
}

#[derive(Deserialize, Debug)]
pub(crate) struct ServerError {
    #[serde(rename = "errorCode")]
    error_code: String,

    #[serde(rename = "errorMessage")]
    error_message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_error_response_preserves_status_and_body_in_response_parse() {
        let raw = bytes::Bytes::from_static(b"<html>bad gateway</html>");
        let err = Error::server_error(
            http::StatusCode::BAD_GATEWAY,
            Some("req-1".to_string()),
            raw.clone(),
        );
        match err {
            Error::ResponseParse(resp_err) => {
                assert_eq!(resp_err.http_status(), Some(502));
                assert_eq!(resp_err.request_id(), Some("req-1"));
                assert_eq!(resp_err.raw_body(), Some(raw.as_ref()));
                let rendered = resp_err.to_string();
                assert!(rendered.contains("502"));
                assert!(rendered.contains("<html>bad gateway</html>"));
            }
            other => panic!("expected ResponseParse, got {other:?}"),
        }
    }

    #[test]
    fn empty_error_response_preserves_status_and_empty_body() {
        let err = Error::server_error(
            http::StatusCode::SERVICE_UNAVAILABLE,
            None,
            bytes::Bytes::new(),
        );
        match err {
            Error::ResponseParse(resp_err) => {
                assert_eq!(resp_err.http_status(), Some(503));
                assert_eq!(resp_err.request_id(), None);
                assert_eq!(resp_err.raw_body(), Some(&[][..]));
            }
            other => panic!("expected ResponseParse, got {other:?}"),
        }
    }

    #[test]
    fn large_multibyte_body_is_preserved_and_safely_truncated_in_display() {
        // Place a 3-byte UTF-8 character across the 512-byte display boundary.
        let mut raw = vec![b'a'; MAX_DISPLAY_BODY_BYTES - 1];
        raw.extend_from_slice("中".as_bytes());
        raw.extend_from_slice(b"tail");
        let bytes = bytes::Bytes::from(raw.clone());

        let err = Error::server_error(http::StatusCode::BAD_GATEWAY, None, bytes);
        match err {
            Error::ResponseParse(resp_err) => {
                assert_eq!(resp_err.raw_body(), Some(raw.as_slice()));
                let rendered = resp_err.to_string();
                assert!(rendered.contains("truncated"));
                assert!(rendered.contains(&format!("{} bytes total", raw.len())));
            }
            other => panic!("expected ResponseParse, got {other:?}"),
        }
    }

    #[test]
    fn valid_sls_json_error_still_returns_server_variant() {
        let body =
            bytes::Bytes::from_static(br#"{"errorCode":"ServerBusy","errorMessage":"try later"}"#);
        let err = Error::server_error(
            http::StatusCode::SERVICE_UNAVAILABLE,
            Some("req-2".to_string()),
            body,
        );
        match err {
            Error::Server {
                error_code,
                error_message,
                http_status,
                request_id,
            } => {
                assert_eq!(error_code, "ServerBusy");
                assert_eq!(error_message, "try later");
                assert_eq!(http_status, 503);
                assert_eq!(request_id.as_deref(), Some("req-2"));
            }
            other => panic!("expected Server, got {other:?}"),
        }
    }
}
