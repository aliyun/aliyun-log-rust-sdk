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
    async fn test_metric_store_lifecycle() {
        init();
        let project = &TEST_ENV.project;
        let name = format!("{}-ms-test", TEST_ENV.logstore);

        let _ = TEST_CLIENT.delete_metric_store(project, &name).send().await;
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        TEST_CLIENT
            .create_metric_store(project, &name)
            .shard_count(2)
            .ttl(30)
            .metric_type("prometheus")
            .send()
            .await
            .unwrap();

        let ms = TEST_CLIENT
            .get_metric_store(project, &name)
            .send()
            .await
            .unwrap();
        assert_eq!(ms.get_body().name(), &name);
        assert_eq!(*ms.get_body().ttl(), 30);

        let list = TEST_CLIENT
            .list_metric_stores(project, 0, 100)
            .name(&name)
            .send()
            .await
            .unwrap();
        assert!(list.get_body().metric_stores().contains(&name));

        TEST_CLIENT
            .update_metric_store(project, &name)
            .ttl(60)
            .send()
            .await
            .unwrap();

        let mode = TEST_CLIENT
            .get_metric_store_metering_mode(project, &name)
            .send()
            .await
            .unwrap();
        assert!(!mode.get_body().metering_mode().is_empty());

        TEST_CLIENT
            .update_metric_store_metering_mode(project, &name)
            .metering_mode("ChargeByDataIngest")
            .send()
            .await
            .unwrap();

        TEST_CLIENT
            .delete_metric_store(project, &name)
            .send()
            .await
            .unwrap();
    }
}
