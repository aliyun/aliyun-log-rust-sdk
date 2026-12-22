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
    async fn test_metric_store_metering_mode() {
        init();
        let project = &TEST_ENV.project;
        let metric_store = format!("{}-ms-metering-test", TEST_ENV.logstore);

        let _ = TEST_CLIENT
            .delete_metric_store(project, &metric_store)
            .send()
            .await;
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        TEST_CLIENT
            .create_metric_store(project, &metric_store)
            .shard_count(1)
            .ttl(1)
            .metric_type("prometheus")
            .send()
            .await
            .unwrap();
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        let mode_resp = TEST_CLIENT
            .get_metric_store_metering_mode(project, &metric_store)
            .send()
            .await
            .unwrap();
        assert!(!mode_resp.get_body().metering_mode().is_empty());

        TEST_CLIENT
            .update_metric_store_metering_mode(project, &metric_store)
            .metering_mode("ChargeByDataIngest")
            .send()
            .await
            .unwrap();

        let updated = TEST_CLIENT
            .get_metric_store_metering_mode(project, &metric_store)
            .send()
            .await
            .unwrap();
        assert_eq!(updated.get_body().metering_mode(), "ChargeByDataIngest");

        TEST_CLIENT
            .delete_metric_store(project, &metric_store)
            .send()
            .await
            .unwrap();
    }
}
