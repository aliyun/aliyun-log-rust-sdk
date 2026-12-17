mod common;

#[cfg(test)]
mod tests {
    use crate::common::*;
    use aliyun_log_rust_sdk::Client;
    use aliyun_log_rust_sdk::*;
    use lazy_static::lazy_static;

    lazy_static! {
        static ref TEST_CLIENT: Client = {
            Client::from_config(
                Config::builder()
                    .access_key(&TEST_ENV.access_key_id, &TEST_ENV.access_key_secret)
                    .endpoint(&TEST_ENV.endpoint)
                    .build()
                    .unwrap(),
            )
            .unwrap()
        };
    }

    fn init() {
        let _ = env_logger::builder()
            .is_test(true)
            .filter_level(log::LevelFilter::Debug)
            .try_init();
    }

    #[tokio::test]
    async fn test_logtail_pipeline_config_lifecycle() {
        init();
        let project = &TEST_ENV.project;
        let logstore = &TEST_ENV.logstore;
        let config_name = format!("{}-pipeline-test", logstore);

        let _ = TEST_CLIENT
            .delete_logtail_pipeline_config(project, &config_name)
            .send()
            .await;

        TEST_CLIENT
            .create_logtail_pipeline_config(project, &config_name)
            .inputs(vec![serde_json::json!({
                "Type": "input_file",
                "FilePaths": ["/tmp/test/*.log"]
            })])
            .flushers(vec![serde_json::json!({
                "Type": "flusher_sls",
                "Logstore": logstore,
                "TelemetryType": "logs"
            })])
            .log_sample("2026-01-01 00:00:00 INFO sample")
            .send()
            .await
            .unwrap();

        let cfg = TEST_CLIENT
            .get_logtail_pipeline_config(project, &config_name)
            .send()
            .await
            .unwrap();
        assert_eq!(cfg.get_body().config_name(), &config_name);

        let list = TEST_CLIENT
            .list_logtail_pipeline_configs(project, 0, 100)
            .config_name(&config_name)
            .send()
            .await
            .unwrap();
        assert!(list.get_body().configs().contains(&config_name));

        TEST_CLIENT
            .update_logtail_pipeline_config(project, &config_name)
            .inputs(vec![serde_json::json!({
                "Type": "input_file",
                "FilePaths": ["/tmp/test2/*.log"]
            })])
            .flushers(vec![serde_json::json!({
                "Type": "flusher_sls",
                "Logstore": logstore,
                "TelemetryType": "logs"
            })])
            .send()
            .await
            .unwrap();

        TEST_CLIENT
            .delete_logtail_pipeline_config(project, &config_name)
            .send()
            .await
            .unwrap();
    }
}
