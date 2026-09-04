use crate::credentials::{CredentialsCache, CredentialsSource, DEFAULT_FETCH_TIMEOUT};
use crate::ConfigError;
use crate::{
    static_credentials_provider, CredentialsProvider, ExternalManagedCredentials,
    SharedCredentialsProvider,
};
use std::sync::Arc;
use std::time::Duration;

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
    pub(crate) retry_policy: RetryPolicy,
}

impl Config {
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::new()
    }

    /// Override the number of HTTP retries after the initial attempt.
    /// Set to zero when a producer or another caller owns the retry policy.
    pub fn with_max_retry(mut self, max_retry: u32) -> Self {
        self.retry_policy.max_retries = max_retry;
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
    retry_policy: Option<RetryPolicy>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set HTTP retries after the initial attempt (default: 3).
    /// Zero disables HTTP retries. Credentials fetching has its own policy.
    pub fn max_retry(mut self, max_retry: u32) -> Self {
        self.retry_policy = Some(self.retry_policy.unwrap_or_default().max_retries(max_retry));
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
    /// * `timeout` - The connection timeout duration
    pub fn connection_timeout(mut self, connection_timeout: std::time::Duration) -> Self {
        self.connection_timeout = Some(connection_timeout);
        self
    }

    /// Set the request timeout.
    ///
    /// # Arguments
    ///
    /// * `timeout` - The request timeout duration
    pub fn request_timeout(mut self, request_timeout: std::time::Duration) -> Self {
        self.request_timeout = Some(request_timeout);
        self
    }

    /// Configure retry behavior.
    pub fn retry_policy(mut self, retry_policy: RetryPolicy) -> Self {
        self.retry_policy = Some(retry_policy);
        self
    }

    /// Build the client with the configured settings.
    pub fn build(self) -> Result<Config, ConfigError> {
        let endpoint = self.validate_endpoint()?;
        self.validate_credentials()?;

        let connection_timeout = self
            .connection_timeout
            .unwrap_or(DEFAULT_CONNECTION_TIMEOUT);

        let request_timeout = self.request_timeout.unwrap_or(DEFAULT_REQUEST_TIMEOUT);
        if connection_timeout.is_zero() || request_timeout.is_zero() {
            return Err(ConfigError::InvalidClientConfig(anyhow::anyhow!(
                "connection_timeout and request_timeout must be greater than zero"
            )));
        }
        let retry_policy = self.retry_policy.unwrap_or_default();
        retry_policy.validate()?;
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
            retry_policy,
        })
    }

    fn validate_endpoint(&self) -> Result<Endpoint, ConfigError> {
        let endpoint = self
            .endpoint
            .as_ref()
            .ok_or_else(|| ConfigError::InvalidEndpoint("Endpoint not provided".to_string()))?;

        let endpoint = if endpoint.contains("://") {
            endpoint.to_string()
        } else {
            format!("{DEFAULT_SCHEME}{endpoint}")
        };
        let parsed = url::Url::parse(&endpoint)
            .map_err(|_| ConfigError::InvalidEndpoint(endpoint.clone()))?;
        let scheme = match parsed.scheme() {
            "http" => SCHEME_HTTP,
            "https" => SCHEME_HTTPS,
            _ => return Err(ConfigError::InvalidEndpoint(endpoint)),
        };
        if parsed.host().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.path() != "/"
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(ConfigError::InvalidEndpoint(endpoint));
        }
        // Preserve the endpoint's spelling: the client prefixes the project to
        // this authority. URL normalization of abbreviated IPv4 endpoints would
        // change that resulting hostname (e.g. 127 + 0.0.1).
        let domain = endpoint[scheme.len()..].trim_end_matches('/').to_string();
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
        if self.access_key_id.as_deref().is_none_or(str::is_empty)
            || self.access_key_secret.as_deref().is_none_or(str::is_empty)
        {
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
const SCHEME_HTTP: &str = "http://";
const SCHEME_HTTPS: &str = "https://";
const DEFAULT_SCHEME: &str = "https://";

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
        assert_eq!(builder().build().unwrap().retry_policy.max_retries, 3);
        assert_eq!(
            builder()
                .max_retry(0)
                .build()
                .unwrap()
                .retry_policy
                .max_retries,
            0
        );
        assert_eq!(
            builder()
                .build()
                .unwrap()
                .with_max_retry(0)
                .retry_policy
                .max_retries,
            0
        );
    }
}

/// Retry behavior for SLS requests.
#[derive(Clone, Debug)]
pub struct RetryPolicy {
    pub(crate) max_retries: u32,
    pub(crate) base_backoff: Duration,
    pub(crate) max_backoff: Duration,
    pub(crate) max_elapsed: Duration,
    pub(crate) jitter: bool,
}

impl RetryPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn max_retries(mut self, value: u32) -> Self {
        self.max_retries = value;
        self
    }

    pub fn base_backoff(mut self, value: Duration) -> Self {
        self.base_backoff = value;
        self
    }

    pub fn max_backoff(mut self, value: Duration) -> Self {
        self.max_backoff = value;
        self
    }

    pub fn max_elapsed(mut self, value: Duration) -> Self {
        self.max_elapsed = value;
        self
    }

    pub fn jitter(mut self, value: bool) -> Self {
        self.jitter = value;
        self
    }

    fn validate(&self) -> Result<(), ConfigError> {
        if self.base_backoff > self.max_backoff {
            return Err(ConfigError::InvalidClientConfig(anyhow::anyhow!(
                "retry base_backoff must not exceed max_backoff"
            )));
        }
        if self.max_retries > 0 && self.max_elapsed.is_zero() {
            return Err(ConfigError::InvalidClientConfig(anyhow::anyhow!(
                "retry max_elapsed must be greater than zero"
            )));
        }
        Ok(())
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(10),
            max_elapsed: Duration::from_secs(90),
            jitter: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_defaults_to_https() {
        let config = Config::builder()
            .endpoint("cn-hangzhou.log.aliyuncs.com")
            .access_key("id", "secret")
            .build()
            .expect("valid config");
        assert_eq!(config.endpoint.scheme, "https://");
    }

    #[test]
    fn endpoint_preserves_authority_for_project_prefixing() {
        let config = Config::builder()
            .endpoint("http://0.0.1:1234")
            .access_key("id", "secret")
            .build()
            .unwrap();
        assert_eq!(config.endpoint.domain, "0.0.1:1234");
    }

    #[test]
    fn endpoint_rejects_paths_and_credentials() {
        for endpoint in ["https://example.com/path", "https://user@example.com"] {
            assert!(Config::builder()
                .endpoint(endpoint)
                .access_key("id", "secret")
                .build()
                .is_err());
        }
    }
}
