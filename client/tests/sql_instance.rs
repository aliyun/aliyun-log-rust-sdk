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
    async fn test_sql_instance() {
        init();
        let project = &TEST_ENV.project;

        TEST_CLIENT
            .create_sql_instance(project)
            .cu(2)
            .use_as_default(false)
            .send()
            .await
            .unwrap();

        TEST_CLIENT
            .update_sql_instance(project)
            .cu(4)
            .use_as_default(false)
            .send()
            .await
            .unwrap();

        let resp = TEST_CLIENT.get_sql_instance(project).send().await.unwrap();
        assert!(!resp.get_body().sql_instances().is_empty());
    }
}
