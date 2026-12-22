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
    fn test_metric_store_apis() {
        let client = test_client();

        let encrypt_conf = MetricStoreEncryptConf::new(true, "default").with_user_cmk(
            MetricStoreEncryptUserCmkConf::new("cmk-1", "acs:ram::123:role/r", "cn-hangzhou"),
        );

        // 1. create_metric_store
        let (_, create_req) = client
            .create_metric_store("my-proj", "ms-1")
            .shard_count(2)
            .ttl(30)
            .metric_type("prometheus")
            .auto_split(true)
            .max_split_shard(64)
            .append_meta(false)
            .hot_ttl(7)
            .infrequent_access_ttl(15)
            .encrypt_conf(encrypt_conf.clone())
            .build()
            .unwrap();
        assert_eq!(CreateMetricStoreRequest::HTTP_METHOD, http::Method::POST);
        assert_eq!(create_req.path(), "/metricstores");
        let body = json_body(&create_req);
        assert_eq!(body["name"], "ms-1");
        assert_eq!(body["shardCount"], 2);
        assert_eq!(body["ttl"], 30);
        assert_eq!(body["hot_ttl"], 7);
        assert_eq!(body["infrequentAccessTTL"], 15);
        assert_eq!(body["metricType"], "prometheus");
        assert_eq!(body["encryptConf"]["enable"], true);
        assert_eq!(body["encryptConf"]["encryptType"], "default");
        assert_eq!(body["encryptConf"]["userCmkInfo"]["cmkKeyId"], "cmk-1");
        assert_eq!(
            body["encryptConf"]["userCmkInfo"]["regionId"],
            "cn-hangzhou"
        );
        assert!(body.get("encrypt_conf").is_none());
        assert!(body.get("mode").is_none());
        assert!(body.get("resourceGroupId").is_none());
        assert!(body.get("shardingPolicy").is_none());

        // 2. get_metric_store (also verifies unknown shardingPolicy is safely ignored)
        let (_, get_req) = client.get_metric_store("my-proj", "ms-1").build().unwrap();
        assert_eq!(GetMetricStoreRequest::HTTP_METHOD, http::Method::GET);
        assert_eq!(get_req.path(), "/metricstores/ms-1");
        let get_resp = parse_response::<GetMetricStoreResponse>(
            br#"{
                    "name": "ms-1",
                    "shardCount": 2,
                    "ttl": 30,
                    "appendMeta": false,
                    "autoSplit": true,
                    "maxSplitShard": 64,
                    "mode": "standard",
                    "metricType": "prometheus",
                    "hot_ttl": 7,
                    "infrequentAccessTTL": 15,
                    "processorId": "proc-1",
                    "resourceGroupId": "rg-1",
                    "shardingPolicy": {"hashKey": true},
                    "encryptConf": {
                        "enable": true,
                        "encryptType": "default",
                        "userCmkInfo": {
                            "cmkKeyId": "cmk-1",
                            "arn": "acs:ram::123:role/r",
                            "regionId": "cn-hangzhou"
                        }
                    },
                    "createTime": 1700000000,
                    "lastModifyTime": 1700000100
                }"#,
        );
        assert_eq!(get_resp.name(), "ms-1");
        assert_eq!(*get_resp.shard_count(), 2);
        assert_eq!(*get_resp.hot_ttl(), Some(7));
        assert_eq!(*get_resp.infrequent_access_ttl(), Some(15));
        assert_eq!(get_resp.encrypt_conf().as_ref(), Some(&encrypt_conf));

        // 3. update_metric_store
        let (_, upd_req) = client
            .update_metric_store("my-proj", "ms-1")
            .ttl(60)
            .hot_ttl(10)
            .build()
            .unwrap();
        assert_eq!(UpdateMetricStoreRequest::HTTP_METHOD, http::Method::PUT);
        assert_eq!(upd_req.path(), "/metricstores/ms-1");
        assert_eq!(json_body(&upd_req)["ttl"], 60);
        assert_eq!(json_body(&upd_req)["hot_ttl"], 10);
        assert!(json_body(&upd_req).get("metricType").is_none());
        assert!(json_body(&upd_req).get("mode").is_none());
        assert!(json_body(&upd_req).get("shardingPolicy").is_none());

        // 4. delete_metric_store
        let (_, del_req) = client
            .delete_metric_store("my-proj", "ms-1")
            .build()
            .unwrap();
        assert_eq!(DeleteMetricStoreRequest::HTTP_METHOD, http::Method::DELETE);
        assert_eq!(del_req.path(), "/metricstores/ms-1");

        // 5. list_metric_stores
        let (_, list_req) = client
            .list_metric_stores("my-proj", 0, 20)
            .name("ms-")
            .mode("standard")
            .build()
            .unwrap();
        assert_eq!(ListMetricStoresRequest::HTTP_METHOD, http::Method::GET);
        assert_eq!(list_req.path(), "/metricstores");
        assert_eq!(
            list_req.query_params(),
            Some(vec![
                ("offset".to_string(), "0".to_string()),
                ("size".to_string(), "20".to_string()),
                ("name".to_string(), "ms-".to_string()),
                ("mode".to_string(), "standard".to_string()),
            ])
        );
        let list_resp = parse_response::<ListMetricStoresResponse>(
            br#"{"count": 1, "total": 1, "metricstores": ["ms-1"]}"#,
        );
        assert_eq!(list_resp.metric_stores(), &vec!["ms-1".to_string()]);
    }

    #[test]
    fn test_metric_store_metering_mode() {
        let client = test_client();

        let (_, gmm_req) = client
            .get_metric_store_metering_mode("my-proj", "ms-1")
            .build()
            .unwrap();
        assert_eq!(
            GetMetricStoreMeteringModeRequest::HTTP_METHOD,
            http::Method::GET
        );
        assert_eq!(gmm_req.project(), Some("my-proj"));
        assert_eq!(gmm_req.path(), "/metricstores/ms-1/meteringmode");
        let gmm_resp = parse_response::<GetMetricStoreMeteringModeResponse>(
            br#"{"meteringMode": "ChargeByFunction"}"#,
        );
        assert_eq!(gmm_resp.metering_mode(), "ChargeByFunction");

        let (_, umm_req) = client
            .update_metric_store_metering_mode("my-proj", "ms-1")
            .metering_mode("ChargeByDataIngest")
            .build()
            .unwrap();
        assert_eq!(
            UpdateMetricStoreMeteringModeRequest::HTTP_METHOD,
            http::Method::PUT
        );
        assert_eq!(
            UpdateMetricStoreMeteringModeRequest::CONTENT_TYPE,
            Some(LOG_JSON)
        );
        assert_eq!(umm_req.path(), "/metricstores/ms-1/meteringmode");
        assert_eq!(json_body(&umm_req)["meteringMode"], "ChargeByDataIngest");

        let err = client
            .update_metric_store_metering_mode("my-proj", "ms-1")
            .build()
            .err()
            .unwrap();
        assert!(err.to_string().contains("metering_mode"));
    }
}
