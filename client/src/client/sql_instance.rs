use super::*;

mod create_sql_instance;
pub use create_sql_instance::*;

mod update_sql_instance;
pub use update_sql_instance::*;

mod get_sql_instance;
pub use get_sql_instance::*;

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
    fn test_sql_instance_apis() {
        let client = test_client();

        // 1. create_sql_instance
        let (_, create_req) = client
            .create_sql_instance("my-proj")
            .cu(4)
            .use_as_default(true)
            .build()
            .unwrap();
        assert_eq!(CreateSqlInstanceRequest::HTTP_METHOD, http::Method::POST);
        assert_eq!(create_req.path(), "/sqlinstance");
        assert_eq!(json_body(&create_req)["cu"], 4);
        assert_eq!(json_body(&create_req)["useAsDefault"], true);

        let err = client
            .create_sql_instance("my-proj")
            .cu(4)
            .build()
            .err()
            .unwrap();
        assert!(err.to_string().contains("use_as_default"));

        // 2. update_sql_instance
        let (_, upd_req) = client
            .update_sql_instance("my-proj")
            .cu(8)
            .use_as_default(false)
            .build()
            .unwrap();
        assert_eq!(UpdateSqlInstanceRequest::HTTP_METHOD, http::Method::PUT);
        assert_eq!(upd_req.path(), "/sqlinstance");
        assert_eq!(json_body(&upd_req)["cu"], 8);
        assert_eq!(json_body(&upd_req)["useAsDefault"], false);

        // 3. get_sql_instance
        let (_, get_req) = client.get_sql_instance("my-proj").build().unwrap();
        assert_eq!(GetSqlInstanceRequest::HTTP_METHOD, http::Method::GET);
        assert_eq!(get_req.path(), "/sqlinstance");
        let get_resp = parse_response::<GetSqlInstanceResponse>(
            br#"[{"name": "group1", "cu": 8, "createTime": 1710230272, "updateTime": 1710230300, "useAsDefault": false}]"#,
        );
        assert_eq!(get_resp.sql_instances().len(), 1);
        assert_eq!(get_resp.sql_instances()[0].name(), "group1");
        assert_eq!(*get_resp.sql_instances()[0].cu(), 8);
        assert_eq!(*get_resp.sql_instances()[0].use_as_default(), Some(false));

        let null_sql_resp = parse_response::<GetSqlInstanceResponse>(
            br#"[
                {"name": "group1", "cu": 4, "createTime": 1710230272, "updateTime": 1710230300},
                {"name": "group2", "cu": 8, "createTime": 1710230272, "updateTime": 1710230300, "useAsDefault": null}
            ]"#,
        );
        assert_eq!(*null_sql_resp.sql_instances()[0].use_as_default(), None);
        assert_eq!(*null_sql_resp.sql_instances()[1].use_as_default(), None);

        let empty_body_resp = parse_response::<GetSqlInstanceResponse>(b"");
        assert!(empty_body_resp.sql_instances().is_empty());

        let empty_array_resp = parse_response::<GetSqlInstanceResponse>(b"[]");
        assert!(empty_array_resp.sql_instances().is_empty());
    }
}
