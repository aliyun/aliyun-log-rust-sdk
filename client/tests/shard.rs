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
    async fn test_split_and_merge_shard() {
        init();
        let project = &TEST_ENV.project;
        let logstore = format!("{}-shard-test", TEST_ENV.logstore);

        let _ = TEST_CLIENT.delete_logstore(project, &logstore).send().await;
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        TEST_CLIENT
            .create_logstore(project, &logstore)
            .shard_count(1)
            .ttl(1)
            .send()
            .await
            .unwrap();
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        let split_resp = TEST_CLIENT
            .split_shard(project, &logstore, 0)
            .shard_count(2)
            .send()
            .await
            .unwrap();
        assert!(split_resp.get_body().shards().len() >= 2);

        let readwrite_shards: Vec<_> = split_resp
            .get_body()
            .shards()
            .iter()
            .filter(|s| s.status() == "readwrite")
            .collect();
        if let Some(left) = readwrite_shards.first() {
            let merge_resp = TEST_CLIENT
                .merge_shard(project, &logstore, *left.shard_id())
                .send()
                .await
                .unwrap();
            assert!(!merge_resp.get_body().shards().is_empty());
        }

        TEST_CLIENT
            .delete_logstore(project, &logstore)
            .send()
            .await
            .unwrap();
    }
}
