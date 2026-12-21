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
    async fn test_store_view_lifecycle() {
        init();
        let project = &TEST_ENV.project;
        let logstore = &TEST_ENV.logstore;
        let sv_name = "rust_sdk_storeview_test";

        let _ = TEST_CLIENT.delete_store_view(project, sv_name).send().await;

        TEST_CLIENT
            .create_store_view(project, sv_name)
            .store_type("logstore")
            .stores(vec![StoreViewStore::new(project, logstore)])
            .send()
            .await
            .unwrap();

        let sv = TEST_CLIENT
            .get_store_view(project, sv_name)
            .send()
            .await
            .unwrap();
        assert_eq!(sv.get_body().store_type(), "logstore");
        assert_eq!(sv.get_body().stores().len(), 1);

        let list = TEST_CLIENT
            .list_store_views(project, 0, 100)
            .name(sv_name)
            .send()
            .await
            .unwrap();
        assert!(list.get_body().store_views().contains(&sv_name.to_string()));

        TEST_CLIENT
            .update_store_view(project, sv_name)
            .store_type("logstore")
            .stores(vec![
                StoreViewStore::new(project, logstore).with_query("*")
            ])
            .send()
            .await
            .unwrap();

        let idx = TEST_CLIENT
            .get_store_view_index(project, sv_name)
            .send()
            .await
            .unwrap();
        let _ = idx.get_body().indexes();

        TEST_CLIENT
            .delete_store_view(project, sv_name)
            .send()
            .await
            .unwrap();
    }
}
