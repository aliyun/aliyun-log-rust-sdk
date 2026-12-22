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

        let initial = TEST_CLIENT.get_sql_instance(project).send().await.unwrap();
        let original = initial
            .get_body()
            .sql_instances()
            .first()
            .map(|inst| (*inst.cu(), inst.use_as_default().unwrap_or(false)));

        let result: Result<()> = async {
            if original.is_none() {
                TEST_CLIENT
                    .create_sql_instance(project)
                    .cu(2)
                    .use_as_default(false)
                    .send()
                    .await?;
            }

            TEST_CLIENT
                .update_sql_instance(project)
                .cu(4)
                .use_as_default(false)
                .send()
                .await?;

            let resp = TEST_CLIENT.get_sql_instance(project).send().await?;
            let instances = resp.get_body().sql_instances();
            assert!(!instances.is_empty());
            assert_eq!(*instances[0].cu(), 4);
            assert_eq!(*instances[0].use_as_default(), Some(false));
            Ok(())
        }
        .await;

        let cleanup_result = match original {
            Some((orig_cu, orig_default)) => {
                TEST_CLIENT
                    .update_sql_instance(project)
                    .cu(orig_cu)
                    .use_as_default(orig_default)
                    .send()
                    .await
            }
            None => {
                // SLS does not provide a DeleteSqlInstance API; setting cu = 0 disables Dedicated SQL.
                TEST_CLIENT
                    .update_sql_instance(project)
                    .cu(0)
                    .use_as_default(false)
                    .send()
                    .await
            }
        };

        result.unwrap();
        cleanup_result.unwrap();
    }
}
