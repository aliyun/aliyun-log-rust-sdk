use serde::{Deserialize, Serialize};

use super::*;

mod create_metric_store;
pub use create_metric_store::*;

mod get_metric_store;
pub use get_metric_store::*;

mod update_metric_store;
pub use update_metric_store::*;

mod delete_metric_store;
pub use delete_metric_store::*;

mod list_metric_stores;
pub use list_metric_stores::*;

mod get_metric_store_metering_mode;
pub use get_metric_store_metering_mode::*;

mod update_metric_store_metering_mode;
pub use update_metric_store_metering_mode::*;

/// Encryption configuration for a MetricStore (`/metricstores` API uses camelCase keys).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetricStoreEncryptConf {
    /// Whether to enable encryption
    pub enable: bool,

    /// Encryption algorithm type (for example: `default`, `m4`, `sm4_ecb`, `sm4_cbc`, `sm4_gcm`,
    /// `aes_ecb`, `aes_cbc`, `aes_cfb`, `aes_ofb`, `aes_gcm`)
    #[serde(rename = "encryptType", skip_serializing_if = "Option::is_none")]
    pub encrypt_type: Option<String>,

    /// User-provided CMK configuration for BYOK
    #[serde(rename = "userCmkInfo", skip_serializing_if = "Option::is_none")]
    pub user_cmk_info: Option<MetricStoreEncryptUserCmkConf>,
}

impl MetricStoreEncryptConf {
    /// Create a new MetricStore encryption configuration.
    pub fn new(enable: bool, encrypt_type: impl Into<String>) -> Self {
        Self {
            enable,
            encrypt_type: Some(encrypt_type.into()),
            user_cmk_info: None,
        }
    }

    /// Set user-provided CMK configuration for BYOK (Bring Your Own Key).
    pub fn with_user_cmk(mut self, user_cmk_info: MetricStoreEncryptUserCmkConf) -> Self {
        self.user_cmk_info = Some(user_cmk_info);
        self
    }
}

/// User-provided CMK configuration for MetricStore BYOK encryption.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetricStoreEncryptUserCmkConf {
    /// CMK (Customer Master Key) ID
    #[serde(rename = "cmkKeyId")]
    pub cmk_key_id: String,

    /// RAM role ARN
    pub arn: String,

    /// Region ID where the CMK is located
    #[serde(rename = "regionId")]
    pub region_id: String,
}

impl MetricStoreEncryptUserCmkConf {
    /// Create a new MetricStore user CMK configuration.
    pub fn new(
        cmk_key_id: impl Into<String>,
        arn: impl Into<String>,
        region_id: impl Into<String>,
    ) -> Self {
        Self {
            cmk_key_id: cmk_key_id.into(),
            arn: arn.into(),
            region_id: region_id.into(),
        }
    }
}
