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
    async fn test() {
        init();
        let project = &TEST_ENV.project;
        let logstore = &TEST_ENV.logstore;

        let shards_resp = TEST_CLIENT
            .list_shards(project, logstore)
            .send()
            .await
            .unwrap();
        let shard_id = *shards_resp.get_body().shards()[0].shard_id();

        let cursor_resp = TEST_CLIENT
            .get_cursor(project, logstore, shard_id)
            .cursor_pos(get_cursor_models::CursorPos::Begin)
            .send()
            .await
            .unwrap();
        let cursor = cursor_resp.get_body().cursor();

        let time_resp = TEST_CLIENT
            .get_cursor_time(project, logstore, shard_id)
            .cursor(cursor)
            .send()
            .await
            .unwrap();
        assert!(*time_resp.get_body().cursor_time() > 0);
    }
}
