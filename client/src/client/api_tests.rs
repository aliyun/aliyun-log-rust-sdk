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
fn test_get_histograms_post_request_and_response() {
    let client = test_client();
    let (_, req) = client
        .get_histograms("my-proj", "my-logstore")
        .from(1700000000)
        .to(1700003600)
        .from_ns_part(10)
        .to_ns_part(20)
        .topic("app")
        .query("level:ERROR")
        .shard(1)
        .accurate(true)
        .interval(60)
        .reverse(false)
        .build()
        .unwrap();

    assert_eq!(GetHistogramsRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(GetHistogramsRequest::CONTENT_TYPE, Some(LOG_JSON));
    assert_eq!(req.project(), Some("my-proj"));
    assert_eq!(req.path(), "/logstores/my-logstore/histograms");
    assert_eq!(req.query_params(), None);

    let body = json_body(&req);
    assert_eq!(body["from"], 1700000000);
    assert_eq!(body["to"], 1700003600);
    assert_eq!(body["fromNs"], 10);
    assert_eq!(body["toNs"], 20);
    assert_eq!(body["topic"], "app");
    assert_eq!(body["query"], "level:ERROR");
    assert_eq!(body["shard"], 1);
    assert_eq!(body["accurate"], true);
    assert_eq!(body["interval"], 60);
    assert_eq!(body["reverse"], false);

    let err = client
        .get_histograms("my-proj", "my-logstore")
        .from(1700000000)
        .build()
        .err()
        .unwrap();
    assert!(err.to_string().contains("to"));

    let payload = br#"{
        "histograms": [
            {"from": 1700000000, "to": 1700001800, "count": 5, "progress": "Complete"},
            {"from": 1700001800, "to": 1700003600, "count": 7, "progress": "Incomplete"}
        ],
        "meta": {
            "count": 12,
            "progress": "Incomplete",
            "scanBytes": 2048,
            "mode": 2,
            "storeViewErrors": [
                {"projectName": "other-proj", "logstore": "other-ls", "status": 400, "message": "bad query"}
            ]
        }
    }"#;
    let resp = parse_response::<GetHistogramsResponse>(payload);
    assert!(!resp.is_complete());
    assert_eq!(resp.count(), 12i64);
    assert_eq!(
        resp.histograms().iter().map(|h| *h.count()).sum::<i64>(),
        resp.count()
    );
    assert_eq!(resp.histograms().len(), 2);
    assert!(resp.histograms()[0].is_complete());
    assert!(!resp.histograms()[1].is_complete());
    assert_eq!(*resp.meta().scan_bytes(), Some(2048));
    assert_eq!(*resp.meta().mode(), Some(2));
    let errs = resp.meta().store_view_errors().as_ref().unwrap();
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].project_name(), "other-proj");
    assert_eq!(*errs[0].status(), 400);
}

#[test]
fn test_get_cursor_time_request_and_response() {
    let client = test_client();
    let (_, req) = client
        .get_cursor_time("my-proj", "my-logstore", 2)
        .cursor("MTczNzY2OTAzNjAxNzIxODQ1NA==")
        .build()
        .unwrap();

    assert_eq!(GetCursorTimeRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(req.project(), Some("my-proj"));
    assert_eq!(req.path(), "/logstores/my-logstore/shards/2");
    assert_eq!(
        req.query_params(),
        Some(vec![
            ("type".to_string(), "cursor_time".to_string()),
            (
                "cursor".to_string(),
                "MTczNzY2OTAzNjAxNzIxODQ1NA==".to_string()
            ),
        ])
    );

    let err = client
        .get_cursor_time("my-proj", "my-logstore", 2)
        .build()
        .err()
        .unwrap();
    assert!(err.to_string().contains("cursor"));

    let resp_int = parse_response::<GetCursorTimeResponse>(br#"{"cursor_time": 1554260243}"#);
    assert_eq!(*resp_int.cursor_time(), 1554260243);

    let resp_str = parse_response::<GetCursorTimeResponse>(br#"{"cursor_time": "1554260244"}"#);
    assert_eq!(*resp_str.cursor_time(), 1554260244);
}

#[test]
fn test_split_and_merge_shard() {
    let client = test_client();

    let (_, split_req) = client
        .split_shard("my-proj", "my-logstore", 0)
        .key("80000000000000000000000000000000")
        .shard_count(2)
        .build()
        .unwrap();
    assert_eq!(SplitShardRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(split_req.project(), Some("my-proj"));
    assert_eq!(split_req.path(), "/logstores/my-logstore/shards/0");
    assert_eq!(
        split_req.query_params(),
        Some(vec![
            ("action".to_string(), "split".to_string()),
            (
                "key".to_string(),
                "80000000000000000000000000000000".to_string()
            ),
            ("shardCount".to_string(), "2".to_string()),
        ])
    );

    let shards_payload = br#"[
        {"shardID": 0, "status": "readonly", "inclusiveBeginKey": "00", "exclusiveEndKey": "ff", "createTime": 1700000000},
        {"shardID": 1, "status": "readwrite", "inclusiveBeginKey": "00", "exclusiveEndKey": "80", "createTime": 1700000100}
    ]"#;
    let split_resp = parse_response::<SplitShardResponse>(shards_payload);
    assert_eq!(split_resp.shards().len(), 2);
    assert_eq!(*split_resp.shards()[1].shard_id(), 1);

    let (_, merge_req) = client
        .merge_shard("my-proj", "my-logstore", 1)
        .build()
        .unwrap();
    assert_eq!(MergeShardRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(merge_req.project(), Some("my-proj"));
    assert_eq!(merge_req.path(), "/logstores/my-logstore/shards/1");
    assert_eq!(
        merge_req.query_params(),
        Some(vec![("action".to_string(), "merge".to_string())])
    );
    let merge_resp = parse_response::<MergeShardResponse>(shards_payload);
    assert_eq!(merge_resp.shards().len(), 2);
}

#[test]
fn test_logstore_metering_mode() {
    let client = test_client();

    let (_, get_req) = client
        .get_logstore_metering_mode("my-proj", "my-logstore")
        .build()
        .unwrap();
    assert_eq!(GetLogstoreMeteringModeRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(get_req.project(), Some("my-proj"));
    assert_eq!(get_req.path(), "/logstores/my-logstore/meteringmode");

    let get_resp = parse_response::<GetLogstoreMeteringModeResponse>(
        br#"{"meteringMode": "ChargeByDataIngest"}"#,
    );
    assert_eq!(get_resp.metering_mode(), "ChargeByDataIngest");

    let (_, upd_req) = client
        .update_logstore_metering_mode("my-proj", "my-logstore")
        .metering_mode("ChargeByFunction")
        .build()
        .unwrap();
    assert_eq!(
        UpdateLogstoreMeteringModeRequest::HTTP_METHOD,
        http::Method::PUT
    );
    assert_eq!(UpdateLogstoreMeteringModeRequest::CONTENT_TYPE, Some(LOG_JSON));
    assert_eq!(upd_req.path(), "/logstores/my-logstore/meteringmode");
    assert_eq!(json_body(&upd_req)["meteringMode"], "ChargeByFunction");

    let err = client
        .update_logstore_metering_mode("my-proj", "my-logstore")
        .build()
        .err()
        .unwrap();
    assert!(err.to_string().contains("metering_mode"));
}

#[test]
fn test_machine_group_apis() {
    let client = test_client();

    // 1. create_machine_group
    let (_, create_req) = client
        .create_machine_group("my-proj", "mg-1")
        .group_type("")
        .machine_identify_type("ip")
        .machine_list(vec!["10.0.0.1".to_string(), "10.0.0.2".to_string()])
        .group_attribute(
            MachineGroupAttribute::new()
                .with_external_name("ext")
                .with_group_topic("topic-a"),
        )
        .build()
        .unwrap();
    assert_eq!(CreateMachineGroupRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(create_req.path(), "/machinegroups");
    let cbody = json_body(&create_req);
    assert_eq!(cbody["groupName"], "mg-1");
    assert_eq!(cbody["machineIdentifyType"], "ip");
    assert_eq!(cbody["machineList"], json!(["10.0.0.1", "10.0.0.2"]));
    assert_eq!(cbody["groupAttribute"]["externalName"], "ext");
    assert_eq!(cbody["groupAttribute"]["groupTopic"], "topic-a");

    let err = client
        .create_machine_group("my-proj", "mg-1")
        .machine_identify_type("ip")
        .build()
        .err()
        .unwrap();
    assert!(err.to_string().contains("machine_list"));

    // 2. get_machine_group
    let (_, get_req) = client.get_machine_group("my-proj", "mg-1").build().unwrap();
    assert_eq!(GetMachineGroupRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(get_req.path(), "/machinegroups/mg-1");
    let get_resp = parse_response::<GetMachineGroupResponse>(
        br#"{
                "groupName": "mg-1",
                "groupType": "",
                "groupAttribute": {"externalName": "ext", "groupTopic": "topic-a", "osType": "linux"},
                "machineIdentifyType": "ip",
                "machineList": ["10.0.0.1"],
                "createTime": 1700000000,
                "lastModifyTime": 1700000010
            }"#,
    );
    assert_eq!(get_resp.group_name(), "mg-1");
    assert_eq!(get_resp.group_type().as_deref(), Some(""));
    assert_eq!(
        get_resp.group_attribute().as_ref().unwrap().group_topic.as_deref(),
        Some("topic-a")
    );
    assert_eq!(get_resp.machine_list(), &vec!["10.0.0.1".to_string()]);

    let null_mg_resp = parse_response::<GetMachineGroupResponse>(
        br#"{
                "groupName": "mg-2",
                "groupType": null,
                "groupAttribute": null,
                "machineIdentifyType": "ip",
                "machineList": [],
                "createTime": 1700000000,
                "lastModifyTime": 1700000010
            }"#,
    );
    assert_eq!(null_mg_resp.group_type(), &None);
    assert!(null_mg_resp.group_attribute().is_none());

    // 3. update_machine_group
    let (_, upd_req) = client
        .update_machine_group("my-proj", "mg-1")
        .machine_identify_type("userdefined")
        .machine_list(vec!["uid-1".to_string()])
        .build()
        .unwrap();
    assert_eq!(UpdateMachineGroupRequest::HTTP_METHOD, http::Method::PUT);
    assert_eq!(upd_req.path(), "/machinegroups/mg-1");
    assert_eq!(json_body(&upd_req)["groupName"], "mg-1");
    assert_eq!(json_body(&upd_req)["machineIdentifyType"], "userdefined");

    // 4. delete_machine_group
    let (_, del_req) = client.delete_machine_group("my-proj", "mg-1").build().unwrap();
    assert_eq!(DeleteMachineGroupRequest::HTTP_METHOD, http::Method::DELETE);
    assert_eq!(del_req.path(), "/machinegroups/mg-1");

    // 5. list_machine_groups
    let (_, list_req) = client
        .list_machine_groups("my-proj", 0, 50)
        .group_name("mg-")
        .build()
        .unwrap();
    assert_eq!(ListMachineGroupsRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(list_req.path(), "/machinegroups");
    assert_eq!(
        list_req.query_params(),
        Some(vec![
            ("offset".to_string(), "0".to_string()),
            ("size".to_string(), "50".to_string()),
            ("groupName".to_string(), "mg-".to_string()),
        ])
    );
    let list_resp = parse_response::<ListMachineGroupsResponse>(
        br#"{"count": 1, "total": 1, "machinegroups": ["mg-1"]}"#,
    );
    assert_eq!(list_resp.machine_groups(), &vec!["mg-1".to_string()]);

    // 6. update_machine_group_machine
    let (_, add_m_req) = client
        .update_machine_group_machine("my-proj", "mg-1")
        .action(MachineGroupMachineAction::Add)
        .machines(vec!["10.0.0.3".to_string()])
        .build()
        .unwrap();
    assert_eq!(
        UpdateMachineGroupMachineRequest::HTTP_METHOD,
        http::Method::PUT
    );
    assert_eq!(add_m_req.path(), "/machinegroups/mg-1/machines");
    assert_eq!(
        add_m_req.query_params(),
        Some(vec![("action".to_string(), "add".to_string())])
    );
    assert_eq!(json_body(&add_m_req), json!(["10.0.0.3"]));

    let (_, del_m_req) = client
        .update_machine_group_machine("my-proj", "mg-1")
        .action(MachineGroupMachineAction::Delete)
        .machines(vec!["10.0.0.3".to_string()])
        .build()
        .unwrap();
    assert_eq!(
        del_m_req.query_params(),
        Some(vec![("action".to_string(), "delete".to_string())])
    );

    // 7. list_machines
    let (_, lm_req) = client
        .list_machines("my-proj", "mg-1", 0, 100)
        .build()
        .unwrap();
    assert_eq!(ListMachinesRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(lm_req.path(), "/machinegroups/mg-1/machines");
    let lm_resp = parse_response::<ListMachinesResponse>(
        br#"{
                "count": 1,
                "total": 1,
                "machines": [{
                    "ip": "10.0.0.1",
                    "machine-uniqueid": "uuid-1",
                    "userdefined-id": "ud-1",
                    "host-id": "host-1",
                    "lastHeartbeatTime": 1700000123
                }]
            }"#,
    );
    assert_eq!(lm_resp.machines()[0].ip(), "10.0.0.1");
    assert_eq!(lm_resp.machines()[0].machine_uniqueid(), "uuid-1");
    assert_eq!(lm_resp.machines()[0].userdefined_id().as_deref(), Some("ud-1"));
    assert_eq!(lm_resp.machines()[0].host_id().as_deref(), Some("host-1"));
    assert_eq!(*lm_resp.machines()[0].last_heartbeat_time(), 1700000123);

    let lm_null_resp = parse_response::<ListMachinesResponse>(
        br#"{
                "count": 1,
                "total": 1,
                "machines": [{
                    "ip": "10.0.0.2",
                    "machine-uniqueid": "uuid-2",
                    "userdefined-id": null,
                    "lastHeartbeatTime": 1700000124
                }]
            }"#,
    );
    assert_eq!(lm_null_resp.machines()[0].userdefined_id(), &None);
    assert_eq!(lm_null_resp.machines()[0].host_id(), &None);

    // 8. apply_config_to_machine_group
    let (_, apply_req) = client
        .apply_config_to_machine_group("my-proj", "mg-1", "cfg-1")
        .build()
        .unwrap();
    assert_eq!(
        ApplyConfigToMachineGroupRequest::HTTP_METHOD,
        http::Method::PUT
    );
    assert_eq!(apply_req.path(), "/machinegroups/mg-1/configs/cfg-1");

    // 9. remove_config_from_machine_group
    let (_, rem_req) = client
        .remove_config_from_machine_group("my-proj", "mg-1", "cfg-1")
        .build()
        .unwrap();
    assert_eq!(
        RemoveConfigFromMachineGroupRequest::HTTP_METHOD,
        http::Method::DELETE
    );
    assert_eq!(rem_req.path(), "/machinegroups/mg-1/configs/cfg-1");

    // 10. get_applied_configs
    let (_, ac_req) = client
        .get_applied_configs("my-proj", "mg-1")
        .build()
        .unwrap();
    assert_eq!(GetAppliedConfigsRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(ac_req.path(), "/machinegroups/mg-1/configs");
    let ac_resp = parse_response::<GetAppliedConfigsResponse>(
        br#"{"count": 1, "configs": ["cfg-1"]}"#,
    );
    assert_eq!(ac_resp.configs(), &vec!["cfg-1".to_string()]);

    // 11. get_applied_machine_groups
    let (_, amg_req) = client
        .get_applied_machine_groups("my-proj", "cfg-1")
        .build()
        .unwrap();
    assert_eq!(
        GetAppliedMachineGroupsRequest::HTTP_METHOD,
        http::Method::GET
    );
    assert_eq!(amg_req.path(), "/configs/cfg-1/machinegroups");
    let amg_resp = parse_response::<GetAppliedMachineGroupsResponse>(
        br#"{"count": 1, "machinegroups": ["mg-1"]}"#,
    );
    assert_eq!(amg_resp.machine_groups(), &vec!["mg-1".to_string()]);
}

#[test]
fn test_metric_store_apis() {
    let client = test_client();

    let encrypt_conf = MetricStoreEncryptConf::new(true, "default").with_user_cmk(
        MetricStoreEncryptUserCmkConf::new("cmk-1", "acs:ram::123:role/r", "cn-hangzhou"),
    );

    // 1. create_metric_store
    let (_, create_req) = client
        .create_metric_store("my-proj", "ms-1")
        .shard_count(2)
        .ttl(30)
        .mode("standard")
        .metric_type("prometheus")
        .auto_split(true)
        .max_split_shard(64)
        .append_meta(false)
        .hot_ttl(7)
        .infrequent_access_ttl(15)
        .encrypt_conf(encrypt_conf.clone())
        .build()
        .unwrap();
    assert_eq!(CreateMetricStoreRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(create_req.path(), "/metricstores");
    let body = json_body(&create_req);
    assert_eq!(body["name"], "ms-1");
    assert_eq!(body["shardCount"], 2);
    assert_eq!(body["ttl"], 30);
    assert_eq!(body["hot_ttl"], 7);
    assert_eq!(body["infrequentAccessTTL"], 15);
    assert_eq!(body["metricType"], "prometheus");
    assert_eq!(body["encryptConf"]["enable"], true);
    assert_eq!(body["encryptConf"]["encryptType"], "default");
    assert_eq!(body["encryptConf"]["userCmkInfo"]["cmkKeyId"], "cmk-1");
    assert_eq!(body["encryptConf"]["userCmkInfo"]["regionId"], "cn-hangzhou");
    assert!(body.get("encrypt_conf").is_none());
    assert!(body.get("resourceGroupId").is_none());
    assert!(body.get("shardingPolicy").is_none());

    // 2. get_metric_store (also verifies unknown shardingPolicy is safely ignored)
    let (_, get_req) = client.get_metric_store("my-proj", "ms-1").build().unwrap();
    assert_eq!(GetMetricStoreRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(get_req.path(), "/metricstores/ms-1");
    let get_resp = parse_response::<GetMetricStoreResponse>(
        br#"{
                "name": "ms-1",
                "shardCount": 2,
                "ttl": 30,
                "appendMeta": false,
                "autoSplit": true,
                "maxSplitShard": 64,
                "mode": "standard",
                "metricType": "prometheus",
                "hot_ttl": 7,
                "infrequentAccessTTL": 15,
                "processorId": "proc-1",
                "resourceGroupId": "rg-1",
                "shardingPolicy": {"hashKey": true},
                "encryptConf": {
                    "enable": true,
                    "encryptType": "default",
                    "userCmkInfo": {
                        "cmkKeyId": "cmk-1",
                        "arn": "acs:ram::123:role/r",
                        "regionId": "cn-hangzhou"
                    }
                },
                "createTime": 1700000000,
                "lastModifyTime": 1700000100
            }"#,
    );
    assert_eq!(get_resp.name(), "ms-1");
    assert_eq!(*get_resp.shard_count(), 2);
    assert_eq!(*get_resp.hot_ttl(), Some(7));
    assert_eq!(*get_resp.infrequent_access_ttl(), Some(15));
    assert_eq!(get_resp.encrypt_conf().as_ref(), Some(&encrypt_conf));

    // 3. update_metric_store
    let (_, upd_req) = client
        .update_metric_store("my-proj", "ms-1")
        .ttl(60)
        .hot_ttl(10)
        .build()
        .unwrap();
    assert_eq!(UpdateMetricStoreRequest::HTTP_METHOD, http::Method::PUT);
    assert_eq!(upd_req.path(), "/metricstores/ms-1");
    assert_eq!(json_body(&upd_req)["ttl"], 60);
    assert_eq!(json_body(&upd_req)["hot_ttl"], 10);
    assert!(json_body(&upd_req).get("metricType").is_none());
    assert!(json_body(&upd_req).get("shardingPolicy").is_none());

    // 4. delete_metric_store
    let (_, del_req) = client.delete_metric_store("my-proj", "ms-1").build().unwrap();
    assert_eq!(DeleteMetricStoreRequest::HTTP_METHOD, http::Method::DELETE);
    assert_eq!(del_req.path(), "/metricstores/ms-1");

    // 5. list_metric_stores
    let (_, list_req) = client
        .list_metric_stores("my-proj", 0, 20)
        .name("ms-")
        .mode("standard")
        .build()
        .unwrap();
    assert_eq!(ListMetricStoresRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(list_req.path(), "/metricstores");
    assert_eq!(
        list_req.query_params(),
        Some(vec![
            ("offset".to_string(), "0".to_string()),
            ("size".to_string(), "20".to_string()),
            ("name".to_string(), "ms-".to_string()),
            ("mode".to_string(), "standard".to_string()),
        ])
    );
    let list_resp = parse_response::<ListMetricStoresResponse>(
        br#"{"count": 1, "total": 1, "metricstores": ["ms-1"]}"#,
    );
    assert_eq!(list_resp.metric_stores(), &vec!["ms-1".to_string()]);

    // 6. get_metric_store_metering_mode
    let (_, gmm_req) = client
        .get_metric_store_metering_mode("my-proj", "ms-1")
        .build()
        .unwrap();
    assert_eq!(
        GetMetricStoreMeteringModeRequest::HTTP_METHOD,
        http::Method::GET
    );
    assert_eq!(gmm_req.path(), "/metricstores/ms-1/meteringmode");
    let gmm_resp = parse_response::<GetMetricStoreMeteringModeResponse>(
        br#"{"meteringMode": "ChargeByFunction"}"#,
    );
    assert_eq!(gmm_resp.metering_mode(), "ChargeByFunction");

    // 7. update_metric_store_metering_mode
    let (_, umm_req) = client
        .update_metric_store_metering_mode("my-proj", "ms-1")
        .metering_mode("ChargeByDataIngest")
        .build()
        .unwrap();
    assert_eq!(
        UpdateMetricStoreMeteringModeRequest::HTTP_METHOD,
        http::Method::PUT
    );
    assert_eq!(umm_req.path(), "/metricstores/ms-1/meteringmode");
    assert_eq!(json_body(&umm_req)["meteringMode"], "ChargeByDataIngest");
}

#[test]
fn test_store_view_apis() {
    let client = test_client();

    let stores = vec![StoreViewStore::new("p1", "ls1").with_query("level:ERROR")];

    // 1. create_store_view
    let (_, create_req) = client
        .create_store_view("my-proj", "sv_1")
        .store_type("logstore")
        .stores(stores.clone())
        .build()
        .unwrap();
    assert_eq!(CreateStoreViewRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(create_req.path(), "/storeviews");
    let cbody = json_body(&create_req);
    assert_eq!(cbody["name"], "sv_1");
    assert_eq!(cbody["storeType"], "logstore");
    assert_eq!(cbody["stores"][0]["storeName"], "ls1");
    assert_eq!(cbody["stores"][0]["query"], "level:ERROR");

    // 2. get_store_view
    let (_, get_req) = client.get_store_view("my-proj", "sv_1").build().unwrap();
    assert_eq!(GetStoreViewRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(get_req.path(), "/storeviews/sv_1");
    let get_resp = parse_response::<GetStoreViewResponse>(
        br#"{
                "storeType": "logstore",
                "stores": [{"project": "p1", "storeName": "ls1", "query": "level:ERROR"}]
            }"#,
    );
    assert_eq!(get_resp.store_type(), "logstore");
    assert_eq!(get_resp.stores(), &stores);

    // 3. update_store_view
    let (_, upd_req) = client
        .update_store_view("my-proj", "sv_1")
        .store_type("logstore")
        .stores(stores)
        .build()
        .unwrap();
    assert_eq!(UpdateStoreViewRequest::HTTP_METHOD, http::Method::PUT);
    assert_eq!(upd_req.path(), "/storeviews/sv_1");

    // 4. delete_store_view
    let (_, del_req) = client.delete_store_view("my-proj", "sv_1").build().unwrap();
    assert_eq!(DeleteStoreViewRequest::HTTP_METHOD, http::Method::DELETE);
    assert_eq!(del_req.path(), "/storeviews/sv_1");

    // 5. list_store_views
    let (_, list_req) = client
        .list_store_views("my-proj", 0, 50)
        .name("sv_")
        .store_type("logstore")
        .build()
        .unwrap();
    assert_eq!(ListStoreViewsRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(list_req.path(), "/storeviews");
    assert_eq!(
        list_req.query_params(),
        Some(vec![
            ("offset".to_string(), "0".to_string()),
            ("size".to_string(), "50".to_string()),
            ("name".to_string(), "sv_".to_string()),
            ("storeType".to_string(), "logstore".to_string()),
        ])
    );
    let list_resp = parse_response::<ListStoreViewsResponse>(
        br#"{"count": 1, "total": 1, "storeviews": ["sv_1"]}"#,
    );
    assert_eq!(list_resp.store_views(), &vec!["sv_1".to_string()]);

    // 6. get_store_view_index (verifies both project and projectName appearing together)
    let (_, idx_req) = client.get_store_view_index("my-proj", "sv_1").build().unwrap();
    assert_eq!(GetStoreViewIndexRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(idx_req.path(), "/storeviews/sv_1/index");
    let idx_resp = parse_response::<GetStoreViewIndexResponse>(
        br#"{
                "indexes": [{
                    "project": "p1",
                    "projectName": "p1",
                    "logstore": "ls1",
                    "index": {
                        "line": {"caseSensitive": false, "chn": false, "token": [",", " "]},
                        "scan_index": false
                    }
                }],
                "storeViewErrors": [{
                    "project": "p2",
                    "projectName": "p2",
                    "logstore": "ls2",
                    "status": 404,
                    "message": "LogStoreNotExist"
                }]
            }"#,
    );
    let indexes = idx_resp.indexes().as_ref().unwrap();
    let errs = idx_resp.store_view_errors().as_ref().unwrap();
    assert_eq!(indexes.len(), 1);
    assert_eq!(indexes[0].project(), "p1");
    assert_eq!(indexes[0].logstore(), "ls1");
    assert!(indexes[0].index().is_some());
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].project_name(), "p2");

    let empty_project_idx_resp = parse_response::<GetStoreViewIndexResponse>(
        br#"{
                "indexes": [{
                    "project": "",
                    "projectName": "p1",
                    "logstore": "ls1",
                    "index": {
                        "line": {"caseSensitive": false, "chn": false, "token": [",", " "]},
                        "scan_index": false
                    }
                }],
                "storeViewErrors": [{
                    "project": "p2",
                    "projectName": "",
                    "logstore": "ls2",
                    "status": 404,
                    "message": "LogStoreNotExist"
                }]
            }"#,
    );
    assert_eq!(empty_project_idx_resp.indexes().as_ref().unwrap()[0].project(), "p1");
    assert_eq!(
        empty_project_idx_resp.store_view_errors().as_ref().unwrap()[0].project_name(),
        "p2"
    );

    let null_idx_resp = parse_response::<GetStoreViewIndexResponse>(
        br#"{
                "indexes": [{
                    "project": "p1",
                    "logstore": "ls1",
                    "index": null
                }],
                "storeViewErrors": null
            }"#,
    );
    assert!(null_idx_resp.indexes().as_ref().unwrap()[0].index().is_none());
    assert!(null_idx_resp.store_view_errors().is_none());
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

#[test]
fn test_sql_instance_apis() {
    let client = test_client();

    // 1. create_sql_instance
    let (_, create_req) = client
        .create_sql_instance("my-proj")
        .cu(4)
        .use_as_default(true)
        .build()
        .unwrap();
    assert_eq!(CreateSqlInstanceRequest::HTTP_METHOD, http::Method::POST);
    assert_eq!(create_req.path(), "/sqlinstance");
    assert_eq!(json_body(&create_req)["cu"], 4);
    assert_eq!(json_body(&create_req)["useAsDefault"], true);

    let err = client
        .create_sql_instance("my-proj")
        .cu(4)
        .build()
        .err()
        .unwrap();
    assert!(err.to_string().contains("use_as_default"));

    // 2. update_sql_instance
    let (_, upd_req) = client
        .update_sql_instance("my-proj")
        .cu(8)
        .use_as_default(false)
        .build()
        .unwrap();
    assert_eq!(UpdateSqlInstanceRequest::HTTP_METHOD, http::Method::PUT);
    assert_eq!(upd_req.path(), "/sqlinstance");
    assert_eq!(json_body(&upd_req)["cu"], 8);
    assert_eq!(json_body(&upd_req)["useAsDefault"], false);

    // 3. get_sql_instance
    let (_, get_req) = client.get_sql_instance("my-proj").build().unwrap();
    assert_eq!(GetSqlInstanceRequest::HTTP_METHOD, http::Method::GET);
    assert_eq!(get_req.path(), "/sqlinstance");
    let get_resp = parse_response::<GetSqlInstanceResponse>(
        br#"[{"name": "group1", "cu": 8, "createTime": 1710230272, "updateTime": 1710230300, "useAsDefault": false}]"#,
    );
    assert_eq!(get_resp.sql_instances().len(), 1);
    assert_eq!(get_resp.sql_instances()[0].name(), "group1");
    assert_eq!(*get_resp.sql_instances()[0].cu(), 8);
    assert_eq!(*get_resp.sql_instances()[0].use_as_default(), Some(false));

    let null_sql_resp = parse_response::<GetSqlInstanceResponse>(
        br#"[
            {"name": "group1", "cu": 4, "createTime": 1710230272, "updateTime": 1710230300},
            {"name": "group2", "cu": 8, "createTime": 1710230272, "updateTime": 1710230300, "useAsDefault": null}
        ]"#,
    );
    assert_eq!(*null_sql_resp.sql_instances()[0].use_as_default(), None);
    assert_eq!(*null_sql_resp.sql_instances()[1].use_as_default(), None);
}
