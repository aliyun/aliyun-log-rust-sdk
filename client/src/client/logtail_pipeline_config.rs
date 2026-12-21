use super::*;

mod create_logtail_pipeline_config;
pub use create_logtail_pipeline_config::*;

mod get_logtail_pipeline_config;
pub use get_logtail_pipeline_config::*;

mod update_logtail_pipeline_config;
pub use update_logtail_pipeline_config::*;

mod delete_logtail_pipeline_config;
pub use delete_logtail_pipeline_config::*;

mod list_logtail_pipeline_configs;
pub use list_logtail_pipeline_configs::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::Request;
    use crate::response::FromHttpResponse;
    use http::HeaderMap;
    use serde_json::json;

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
    fn test_logtail_pipeline_config_apis() {
        let client = test_client();

        let inputs = vec![json!({"Type": "input_file", "FilePaths": ["/tmp/*.log"]})];
        let flushers = vec![json!({"Type": "flusher_sls", "Logstore": "ls1"})];

        // 1. create_logtail_pipeline_config (normal)
        let (_, create_req) = client
            .create_logtail_pipeline_config("my-proj", "pc-1")
            .inputs(inputs.clone())
            .flushers(flushers.clone())
            .processors(vec![json!({"Type": "processor_parse_regex_native"})])
            .aggregators(vec![json!({"Type": "aggregator_default"})])
            .global(json!({"InputMaxFirstCollectSize": 1024}))
            .log_sample("hello world")
            .build()
            .unwrap();
        assert_eq!(
            CreateLogtailPipelineConfigRequest::HTTP_METHOD,
            http::Method::POST
        );
        assert_eq!(create_req.path(), "/pipelineconfigs");
        let body = json_body(&create_req);
        assert_eq!(body["configName"], "pc-1");
        assert_eq!(body["logSample"], "hello world");
        assert_eq!(body["inputs"][0]["Type"], "input_file");
        assert_eq!(body["flushers"][0]["Type"], "flusher_sls");

        // Validation: missing inputs/flushers when task is absent
        let err = client
            .create_logtail_pipeline_config("my-proj", "pc-1")
            .inputs(inputs.clone())
            .build()
            .err()
            .unwrap();
        assert!(err.to_string().contains("flushers"));

        // Task-based pipeline config succeeds without inputs/flushers
        let (_, task_req) = client
            .create_logtail_pipeline_config("my-proj", "pc-task")
            .task(json!({"Type": "task_example"}))
            .build()
            .unwrap();
        assert_eq!(json_body(&task_req)["task"]["Type"], "task_example");

        // Validation: Value::Null task must not bypass required inputs/flushers
        let null_task_err = client
            .create_logtail_pipeline_config("my-proj", "pc-null-task")
            .task(serde_json::Value::Null)
            .build()
            .err()
            .unwrap();
        assert!(null_task_err.to_string().contains("inputs"));

        let null_upd_task_err = client
            .update_logtail_pipeline_config("my-proj", "pc-null-task")
            .task(serde_json::Value::Null)
            .build()
            .err()
            .unwrap();
        assert!(null_upd_task_err.to_string().contains("inputs"));

        // 2. get_logtail_pipeline_config
        let (_, get_req) = client
            .get_logtail_pipeline_config("my-proj", "pc-1")
            .build()
            .unwrap();
        assert_eq!(
            GetLogtailPipelineConfigRequest::HTTP_METHOD,
            http::Method::GET
        );
        assert_eq!(get_req.path(), "/pipelineconfigs/pc-1");
        let get_resp = parse_response::<GetLogtailPipelineConfigResponse>(
            br#"{
                    "configName": "pc-1",
                    "global": {"UsingOldContentTag": false},
                    "inputs": [{"Type": "input_file"}],
                    "flushers": [{"Type": "flusher_sls"}],
                    "logSample": "hello",
                    "createTime": 1700000000,
                    "lastModifyTime": 1700000001
                }"#,
        );
        assert_eq!(get_resp.config_name(), "pc-1");
        assert_eq!(get_resp.log_sample().as_deref(), Some("hello"));

        // 3. update_logtail_pipeline_config
        let (_, upd_req) = client
            .update_logtail_pipeline_config("my-proj", "pc-1")
            .inputs(inputs)
            .flushers(flushers)
            .build()
            .unwrap();
        assert_eq!(
            UpdateLogtailPipelineConfigRequest::HTTP_METHOD,
            http::Method::PUT
        );
        assert_eq!(upd_req.path(), "/pipelineconfigs/pc-1");
        assert_eq!(json_body(&upd_req)["configName"], "pc-1");

        // 4. delete_logtail_pipeline_config
        let (_, del_req) = client
            .delete_logtail_pipeline_config("my-proj", "pc-1")
            .build()
            .unwrap();
        assert_eq!(
            DeleteLogtailPipelineConfigRequest::HTTP_METHOD,
            http::Method::DELETE
        );
        assert_eq!(del_req.path(), "/pipelineconfigs/pc-1");

        // 5. list_logtail_pipeline_configs
        let (_, list_req) = client
            .list_logtail_pipeline_configs("my-proj", 0, 20)
            .config_name("pc-")
            .logstore_name("ls1")
            .config_type("PipelineConfig")
            .build()
            .unwrap();
        assert_eq!(
            ListLogtailPipelineConfigsRequest::HTTP_METHOD,
            http::Method::GET
        );
        assert_eq!(list_req.path(), "/pipelineconfigs");
        assert_eq!(
            list_req.query_params(),
            Some(vec![
                ("offset".to_string(), "0".to_string()),
                ("size".to_string(), "20".to_string()),
                ("configName".to_string(), "pc-".to_string()),
                ("logstoreName".to_string(), "ls1".to_string()),
                ("configType".to_string(), "PipelineConfig".to_string()),
            ])
        );
        let list_resp = parse_response::<ListLogtailPipelineConfigsResponse>(
            br#"{"count": 1, "total": 1, "configs": ["pc-1"]}"#,
        );
        assert_eq!(list_resp.configs(), &vec!["pc-1".to_string()]);
    }
}
