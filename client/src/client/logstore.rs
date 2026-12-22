use super::*;

mod create_logstore;
pub use create_logstore::*;

mod update_logstore;
pub use update_logstore::*;

mod delete_logstore;
pub use delete_logstore::*;

mod get_logstore;
pub use get_logstore::*;

mod list_logstores;
pub use list_logstores::*;

mod get_logstore_metering_mode;
pub use get_logstore_metering_mode::*;

mod update_logstore_metering_mode;
pub use update_logstore_metering_mode::*;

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
    fn test_logstore_metering_mode() {
        let client = test_client();

        let (_, get_req) = client
            .get_logstore_metering_mode("my-proj", "my-logstore")
            .build()
            .unwrap();
        assert_eq!(
            GetLogstoreMeteringModeRequest::HTTP_METHOD,
            http::Method::GET
        );
        assert_eq!(get_req.project(), Some("my-proj"));
        assert_eq!(get_req.path(), "/logstores/my-logstore/meteringmode");

        let get_resp = parse_response::<GetLogstoreMeteringModeResponse>(
            br#"{"meteringMode": "ChargeByDataIngest"}"#,
        );
        assert_eq!(get_resp.metering_mode(), "ChargeByDataIngest");

        let (_, upd_req) = client
            .update_logstore_metering_mode("my-proj", "my-logstore")
            .metering_mode("ChargeByFunction")
            .build()
            .unwrap();
        assert_eq!(
            UpdateLogstoreMeteringModeRequest::HTTP_METHOD,
            http::Method::PUT
        );
        assert_eq!(
            UpdateLogstoreMeteringModeRequest::CONTENT_TYPE,
            Some(LOG_JSON)
        );
        assert_eq!(upd_req.path(), "/logstores/my-logstore/meteringmode");
        assert_eq!(json_body(&upd_req)["meteringMode"], "ChargeByFunction");

        let err = client
            .update_logstore_metering_mode("my-proj", "my-logstore")
            .build()
            .err()
            .unwrap();
        assert!(err.to_string().contains("metering_mode"));
    }
}
