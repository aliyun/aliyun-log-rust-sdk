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
    async fn test_machine_group_lifecycle() {
        init();
        let project = &TEST_ENV.project;
        let logstore = &TEST_ENV.logstore;
        let group_name = format!("{}-mg-test", logstore);
        let config_name = format!("{}-mg-cfg-test", logstore);

        let _ = TEST_CLIENT
            .remove_config_from_machine_group(project, &group_name, &config_name)
            .send()
            .await;
        let _ = TEST_CLIENT
            .delete_logtail_pipeline_config(project, &config_name)
            .send()
            .await;
        let _ = TEST_CLIENT
            .delete_machine_group(project, &group_name)
            .send()
            .await;

        let result: Result<()> = async {
            TEST_CLIENT
                .create_machine_group(project, &group_name)
                .machine_identify_type("ip")
                .machine_list(vec!["127.0.0.1".to_string()])
                .group_attribute(MachineGroupAttribute::new().with_group_topic("test-topic"))
                .send()
                .await?;

            let mg = TEST_CLIENT
                .get_machine_group(project, &group_name)
                .send()
                .await?;
            assert_eq!(mg.get_body().group_name(), &group_name);

            let list = TEST_CLIENT
                .list_machine_groups(project, 0, 100)
                .group_name(&group_name)
                .send()
                .await?;
            assert!(list.get_body().machine_groups().contains(&group_name));

            TEST_CLIENT
                .update_machine_group(project, &group_name)
                .machine_identify_type("ip")
                .machine_list(vec!["127.0.0.1".to_string(), "127.0.0.2".to_string()])
                .send()
                .await?;

            TEST_CLIENT
                .update_machine_group_machine(project, &group_name)
                .action(MachineGroupMachineAction::Delete)
                .machines(vec!["127.0.0.2".to_string()])
                .send()
                .await?;

            let machines = TEST_CLIENT
                .list_machines(project, &group_name, 0, 100)
                .send()
                .await?;
            let _ = machines.get_body().total();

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
                .send()
                .await?;

            TEST_CLIENT
                .apply_config_to_machine_group(project, &group_name, &config_name)
                .send()
                .await?;

            let applied_configs = TEST_CLIENT
                .get_applied_configs(project, &group_name)
                .send()
                .await?;
            assert!(applied_configs.get_body().configs().contains(&config_name));

            let applied_groups = TEST_CLIENT
                .get_applied_machine_groups(project, &config_name)
                .send()
                .await?;
            assert!(applied_groups
                .get_body()
                .machine_groups()
                .contains(&group_name));

            TEST_CLIENT
                .remove_config_from_machine_group(project, &group_name, &config_name)
                .send()
                .await?;

            Ok(())
        }
        .await;

        let _ = TEST_CLIENT
            .remove_config_from_machine_group(project, &group_name, &config_name)
            .send()
            .await;
        let del_cfg_res = TEST_CLIENT
            .delete_logtail_pipeline_config(project, &config_name)
            .send()
            .await;
        let del_mg_res = TEST_CLIENT
            .delete_machine_group(project, &group_name)
            .send()
            .await;

        result.unwrap();
        del_cfg_res.unwrap();
        del_mg_res.unwrap();
    }
}
