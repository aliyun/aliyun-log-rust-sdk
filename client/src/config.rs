use crate::credentials::{CredentialsCache, CredentialsSource, DEFAULT_FETCH_TIMEOUT};
use crate::utils::is_empty_or_none;
use crate::ConfigError;
use crate::{
    static_credentials_provider, CredentialsProvider, ExternalManagedCredentials,
    SharedCredentialsProvider,
};
use std::sync::Arc;

/// Configuration for the Aliyun Log Service client.
///
/// # Examples
///
/// ```
/// # async fn wrapper() -> aliyun_log_rust_sdk::Result<()> {
/// use aliyun_log_rust_sdk::FromConfig;
/// let config = aliyun_log_rust_sdk::Config::builder()
///     .endpoint("cn-hangzhou.log.aliyuncs.com")
///     .access_key("access_key_id", "access_key_secret")
///     .build()?;
/// let client = aliyun_log_rust_sdk::Client::from_config(config)?;
/// # Ok(())
/// # }
/// ```
///
#[derive(Clone)]
pub struct Config {
    pub(crate) endpoint: Endpoint,
    pub(crate) user_agent: http::HeaderValue,
    pub(crate) credentials: Arc<CredentialsSource>,
    pub(crate) connection_timeout: std::time::Duration,
    pub(crate) request_timeout: std::time::Duration,
    pub(crate) max_retry: u32,
    pub(crate) base_retry_backoff: std::time::Duration,
    pub(crate) max_retry_backoff: std::time::Duration,
}

impl Config {
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::new()
    }

    /// Override the number of HTTP retries after the initial attempt.
    /// Set to zero when a producer or another caller owns the retry policy.
    pub fn with_max_retry(mut self, max_retry: u32) -> Self {
        self.max_retry = max_retry;
        self
    }
}

/// Config builder for creating a new config.
///
/// # Examples
///
/// ```
/// # async fn wrapper() -> aliyun_log_rust_sdk::Result<()> {
/// use aliyun_log_rust_sdk::FromConfig;
/// let config = aliyun_log_rust_sdk::Config::builder()
///     .endpoint("cn-hangzhou.log.aliyuncs.com")
///     .access_key("access_key_id", "access_key_secret")
///     .request_timeout(std::time::Duration::from_secs(60))
///     .connection_timeout(std::time::Duration::from_secs(10))
///     .build()?;
/// let client = aliyun_log_rust_sdk::Client::from_config(config)?;
/// # Ok(())
/// # }
/// ```
///
#[derive(Default)]
pub struct ConfigBuilder {
    endpoint: Option<String>,
    user_agent: Option<String>,
    access_key_id: Option<String>,
    access_key_secret: Option<String>,
    security_token: Option<String>,
    credentials_provider: Option<SharedCredentialsProvider>,
    external_managed_credentials: Option<ExternalManagedCredentials>,
    credentials_fetch_timeout: Option<std::time::Duration>,
    connection_timeout: Option<std::time::Duration>,
    request_timeout: Option<std::time::Duration>,
    max_retry: Option<u32>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set HTTP retries after the initial attempt (default: 3).
    /// Zero disables HTTP retries. Credentials fetching has its own policy.
    pub fn max_retry(mut self, max_retry: u32) -> Self {
        self.max_retry = Some(max_retry);
        self
    }

    /// Set the endpoint for the Aliyun Log Service.
    ///
    /// # Arguments
    ///
    /// * `endpoint` - The endpoint, e.g. "cn-hangzhou.log.aliyuncs.com"
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = Some(endpoint.into());
        self
    }

    /// Set the HTTP User-Agent, replacing the SDK default.
    /// Invalid HTTP header values are rejected by [`Self::build`].
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Set the access key ID and secret for authentication.
    ///
    /// # Arguments
    ///
    /// * `access_key_id` - The access key ID
    /// * `access_key_secret` - The access key secret
    pub fn access_key(
        mut self,
        access_key_id: impl Into<String>,
        access_key_secret: impl Into<String>,
    ) -> Self {
        self.access_key_id = Some(access_key_id.into());
        self.access_key_secret = Some(access_key_secret.into());
        self
    }

    /// Set temporary security token for STS authentication.
    ///
    /// # Arguments
    ///
    /// * `access_key_id` - The temporary access key ID
    /// * `access_key_secret` - The temporary access key secret
    /// * `security_token` - The security token
    pub fn sts(
        mut self,
        access_key_id: impl Into<String>,
        access_key_secret: impl Into<String>,
        security_token: impl Into<String>,
    ) -> Self {
        self.access_key_id = Some(access_key_id.into());
        self.access_key_secret = Some(access_key_secret.into());
        self.security_token = Some(security_token.into());
        self
    }

    /// Use a built-in or custom credentials provider for authentication.
    ///
    /// Use [`crate::ecs_ram_role_credentials_provider`] for ECS role credentials,
    /// [`crate::environment_credentials_provider`] for environment variables, or
    /// [`crate::static_credentials_provider`] for fixed credentials. Custom providers
    /// implement [`CredentialsProvider`]. The client calls the provider when sending
    /// a request; constructing the configuration does not call it. Environment
    /// providers read and validate their values when the provider itself is created.
    ///
    /// The SDK manages refreshes and falls back to previous credentials, even
    /// expired ones, if fetching fails. With no credentials available, requests
    /// return [`crate::Error::Credentials`].
    ///
    /// # Arguments
    ///
    /// * `provider` - A provider or shared handle such as `Arc<dyn CredentialsProvider>`.
    ///
    /// # Errors
    ///
    /// [`Self::build`] rejects configurations combining a provider with
    /// another credentials source, such as [`Self::access_key`] or [`Self::sts`].
    ///
    /// # Examples
    ///
    /// ```
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use aliyun_log_rust_sdk::{ecs_ram_role_credentials_provider, Config};
    ///
    /// let config = Config::builder()
    ///     .endpoint("cn-hangzhou.log.aliyuncs.com")
    ///     .credentials_provider(ecs_ram_role_credentials_provider("my-ecs-role")?)
    ///     .build()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn credentials_provider(mut self, provider: impl CredentialsProvider) -> Self {
        self.credentials_provider = Some(SharedCredentialsProvider::new(provider));
        self
    }

    /// Internal integration support for application-managed credentials.
    ///
    /// Unstable and subject to change. Not intended for downstream application use.
    /// Cannot be combined with access keys, STS configuration, or a provider.
    #[doc(hidden)]
    pub fn external_managed_credentials(mut self, credentials: ExternalManagedCredentials) -> Self {
        self.external_managed_credentials = Some(credentials);
        self
    }

    /// Set the timeout for each credentials fetch attempt (default: 5 seconds).
    ///
    /// Independent of [`Self::request_timeout`], which applies to the SLS HTTP
    /// request. Providers must use nonblocking, cancellation-safe async I/O.
    ///
    /// # Arguments
    ///
    /// * `timeout` - Maximum duration of each credentials fetch attempt, not the
    ///   total duration of a request including retries. Must be nonzero.
    ///
    /// # Errors
    ///
    /// [`Self::build`] returns a configuration error for a zero timeout.
    ///
    /// # Examples
    ///
    /// ```
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// use aliyun_log_rust_sdk::{ecs_ram_role_credentials_provider, Config};
    /// use std::time::Duration;
    ///
    /// let config = Config::builder()
    ///     .endpoint("cn-hangzhou.log.aliyuncs.com")
    ///     .credentials_provider(ecs_ram_role_credentials_provider("my-ecs-role")?)
    ///     .credentials_fetch_timeout(Duration::from_secs(3))
    ///     .build()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn credentials_fetch_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.credentials_fetch_timeout = Some(timeout);
        self
    }

    /// Set the connection timeout.
    ///
    /// # Arguments
    ///
    /// * `connection_timeout` - The connection timeout duration. Must be nonzero;
    ///   [`Self::build`] rejects zero values.
    pub fn connection_timeout(mut self, connection_timeout: std::time::Duration) -> Self {
        self.connection_timeout = Some(connection_timeout);
        self
    }

    /// Set the request timeout.
    ///
    /// # Arguments
    ///
    /// * `request_timeout` - The request timeout duration. Must be nonzero;
    ///   [`Self::build`] rejects zero values.
    pub fn request_timeout(mut self, request_timeout: std::time::Duration) -> Self {
        self.request_timeout = Some(request_timeout);
        self
    }

    /// Build the client with the configured settings.
    pub fn build(self) -> Result<Config, ConfigError> {
        let endpoint = self.validate_endpoint()?;
        self.validate_credentials()?;

        let connection_timeout = self
            .connection_timeout
            .unwrap_or(DEFAULT_CONNECTION_TIMEOUT);
        if connection_timeout.is_zero() {
            return Err(ConfigError::InvalidClientConfig(anyhow::anyhow!(
                "connection_timeout must be greater than zero"
            )));
        }

        let request_timeout = self.request_timeout.unwrap_or(DEFAULT_REQUEST_TIMEOUT);
        if request_timeout.is_zero() {
            return Err(ConfigError::InvalidClientConfig(anyhow::anyhow!(
                "request_timeout must be greater than zero"
            )));
        }
        let fetch_timeout = self
            .credentials_fetch_timeout
            .unwrap_or(DEFAULT_FETCH_TIMEOUT);
        if fetch_timeout.is_zero() {
            return Err(ConfigError::Other(anyhow::anyhow!(
                "credentials fetch timeout must be nonzero"
            )));
        }
        let credentials = match self.external_managed_credentials {
            Some(credentials) => CredentialsSource::External(credentials),
            None => {
                let provider = match self.credentials_provider {
                    Some(provider) => provider,
                    None => SharedCredentialsProvider::new(
                        static_credentials_provider(
                            self.access_key_id.unwrap(),
                            self.access_key_secret.unwrap(),
                            self.security_token,
                        )
                        .map_err(|_| ConfigError::InvalidAccessKey)?,
                    ),
                };
                CredentialsSource::Cached(CredentialsCache::new(provider, fetch_timeout))
            }
        };

        let user_agent = self
            .user_agent
            .unwrap_or_else(crate::utils::user_agent)
            .parse()
            .map_err(|_| ConfigError::Other(anyhow::anyhow!("invalid user_agent header value")))?;
        Ok(Config {
            endpoint,
            user_agent,
            credentials: Arc::new(credentials),
            request_timeout,
            connection_timeout,
            max_retry: self.max_retry.unwrap_or(DEFAULT_MAX_RETRY),
            base_retry_backoff: DEFAULT_BASE_RETRY_BACKOFF,
            max_retry_backoff: DEFAULT_MAX_RETRY_BACKOFF,
        })
    }

    fn validate_endpoint(&self) -> Result<Endpoint, ConfigError> {
        let raw = self
            .endpoint
            .as_ref()
            .ok_or_else(|| ConfigError::InvalidEndpoint("Endpoint not provided".to_string()))?;

        if raw.is_empty()
            || raw
                .bytes()
                .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
        {
            return Err(ConfigError::InvalidEndpoint(raw.to_string()));
        }

        let candidate = if raw.contains("://") {
            raw.to_string()
        } else {
            format!("{DEFAULT_HTTP_SCHEME}{raw}")
        };

        let parsed = url::Url::parse(&candidate)
            .map_err(|_| ConfigError::InvalidEndpoint(raw.to_string()))?;

        let scheme = match parsed.scheme() {
            "http" => SCHEME_HTTP,
            "https" => SCHEME_HTTPS,
            _ => return Err(ConfigError::InvalidEndpoint(raw.to_string())),
        };

        if parsed.host().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.path() != "/"
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(ConfigError::InvalidEndpoint(raw.to_string()));
        }

        // Preserve the raw authority spelling because the client prefixes the
        // project name to `domain` (e.g., `url::Url` IPv4 normalization would
        // alter abbreviated addresses like `0.0.1`).
        let domain = candidate[scheme.len()..].trim_end_matches('/').to_string();
        if domain.is_empty() {
            return Err(ConfigError::InvalidEndpoint(raw.to_string()));
        }

        Ok(Endpoint { domain, scheme })
    }

    fn validate_credentials(&self) -> Result<(), ConfigError> {
        if self.external_managed_credentials.is_some() {
            if self.credentials_provider.is_some()
                || self.access_key_id.is_some()
                || self.access_key_secret.is_some()
                || self.security_token.is_some()
            {
                return Err(ConfigError::Other(anyhow::anyhow!(
                    "external_managed_credentials cannot be combined with credentials_provider, access_key or sts"
                )));
            }
            return Ok(());
        }
        if self.credentials_provider.is_some() {
            if self.access_key_id.is_some()
                || self.access_key_secret.is_some()
                || self.security_token.is_some()
            {
                return Err(ConfigError::Other(anyhow::anyhow!(
                    "credentials_provider cannot be combined with access_key or sts"
                )));
            }
            return Ok(());
        }
        if is_empty_or_none(&self.access_key_id) || is_empty_or_none(&self.access_key_secret) {
            return Err(ConfigError::InvalidAccessKey);
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(crate) struct Endpoint {
    pub(crate) domain: String,
    pub(crate) scheme: &'static str,
}

const DEFAULT_REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);
const DEFAULT_CONNECTION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
const DEFAULT_MAX_RETRY: u32 = 3;
const DEFAULT_BASE_RETRY_BACKOFF: std::time::Duration = std::time::Duration::from_millis(1000);
const DEFAULT_MAX_RETRY_BACKOFF: std::time::Duration = std::time::Duration::from_secs(10);

const SCHEME_HTTP: &str = "http://";
const SCHEME_HTTPS: &str = "https://";
const DEFAULT_HTTP_SCHEME: &str = "http://";

#[cfg(test)]
mod retry_tests {
    use super::*;

    #[test]
    fn user_agent_defaults_and_validation() {
        let builder = || {
            Config::builder()
                .endpoint("cn-hangzhou.log.aliyuncs.com")
                .access_key("id", "secret")
        };
        assert_eq!(
            builder().build().unwrap().user_agent,
            crate::utils::user_agent()
        );
        assert_eq!(
            builder()
                .user_agent("my-app/1.0")
                .build()
                .unwrap()
                .user_agent,
            "my-app/1.0"
        );
        assert!(builder().user_agent("bad\r\nheader").build().is_err());
    }

    #[test]
    fn retry_configuration_is_additive_and_preserves_existing_default() {
        let builder = || {
            Config::builder()
                .endpoint("cn-hangzhou.log.aliyuncs.com")
                .access_key("id", "secret")
        };
        assert_eq!(builder().build().unwrap().max_retry, 3);
        assert_eq!(builder().max_retry(0).build().unwrap().max_retry, 0);
        assert_eq!(builder().build().unwrap().with_max_retry(0).max_retry, 0);
    }

    #[test]
    fn rejects_zero_connection_and_request_timeouts() {
        let base = || {
            Config::builder()
                .endpoint("cn-hangzhou.log.aliyuncs.com")
                .access_key("id", "secret")
        };

        assert!(matches!(
            base().connection_timeout(std::time::Duration::ZERO).build(),
            Err(ConfigError::InvalidClientConfig(_))
        ));
        assert!(matches!(
            base().request_timeout(std::time::Duration::ZERO).build(),
            Err(ConfigError::InvalidClientConfig(_))
        ));

        let config = base()
            .connection_timeout(std::time::Duration::from_secs(5))
            .request_timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap();
        assert_eq!(config.connection_timeout, std::time::Duration::from_secs(5));
        assert_eq!(config.request_timeout, std::time::Duration::from_secs(15));
    }

    #[test]
    fn endpoint_validation_uses_url_and_preserves_defaults() {
        let build = |endpoint: &str| {
            Config::builder()
                .endpoint(endpoint)
                .access_key("id", "secret")
                .build()
        };

        let config = build("cn-hangzhou.log.aliyuncs.com").unwrap();
        assert_eq!(config.endpoint.scheme, "http://");
        assert_eq!(config.endpoint.domain, "cn-hangzhou.log.aliyuncs.com");

        let config = build("http://127.0.0.1:8080").unwrap();
        assert_eq!(config.endpoint.scheme, "http://");
        assert_eq!(config.endpoint.domain, "127.0.0.1:8080");

        let config = build("https://cn-hangzhou.log.aliyuncs.com/").unwrap();
        assert_eq!(config.endpoint.scheme, "https://");
        assert_eq!(config.endpoint.domain, "cn-hangzhou.log.aliyuncs.com");

        let config = build("HTTPS://cn-hangzhou.log.aliyuncs.com").unwrap();
        assert_eq!(config.endpoint.scheme, "https://");
        assert_eq!(config.endpoint.domain, "cn-hangzhou.log.aliyuncs.com");

        let config = build("http://0.0.1:1234").unwrap();
        assert_eq!(config.endpoint.scheme, "http://");
        assert_eq!(config.endpoint.domain, "0.0.1:1234");

        for invalid in [
            "",
            "ftp://example.com",
            "http://",
            "https://example.com/path",
            "https://example.com//",
            "https://example.com?a=1",
            "https://example.com#x",
            "https://user@example.com",
            " https://example.com",
            "http://example.com ",
            "http://example.com:99999",
        ] {
            assert!(
                matches!(build(invalid), Err(ConfigError::InvalidEndpoint(_))),
                "expected invalid endpoint for {invalid:?}"
            );
        }
    }
}
