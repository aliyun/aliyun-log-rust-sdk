use serde::{Deserialize, Serialize};

use super::*;

mod create_machine_group;
pub use create_machine_group::*;

mod get_machine_group;
pub use get_machine_group::*;

mod update_machine_group;
pub use update_machine_group::*;

mod delete_machine_group;
pub use delete_machine_group::*;

mod list_machine_groups;
pub use list_machine_groups::*;

mod update_machine_group_machine;
pub use update_machine_group_machine::*;

mod list_machines;
pub use list_machines::*;

mod apply_config_to_machine_group;
pub use apply_config_to_machine_group::*;

mod remove_config_from_machine_group;
pub use remove_config_from_machine_group::*;

mod get_applied_configs;
pub use get_applied_configs::*;

mod get_applied_machine_groups;
pub use get_applied_machine_groups::*;

/// Attributes of a machine group.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MachineGroupAttribute {
    /// Identifier of the external management system on which the machine group depends.
    #[serde(rename = "externalName", skip_serializing_if = "Option::is_none")]
    pub external_name: Option<String>,

    /// Log topic of the machine group.
    #[serde(rename = "groupTopic", skip_serializing_if = "Option::is_none")]
    pub group_topic: Option<String>,
}

impl MachineGroupAttribute {
    /// Create a new empty [`MachineGroupAttribute`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the external management system name.
    pub fn with_external_name(mut self, external_name: impl Into<String>) -> Self {
        self.external_name = Some(external_name.into());
        self
    }

    /// Set the machine group topic.
    pub fn with_group_topic(mut self, group_topic: impl Into<String>) -> Self {
        self.group_topic = Some(group_topic.into());
        self
    }
}

/// Operation to perform on machines in a machine group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineGroupMachineAction {
    /// Add machines to the machine group (`add`).
    Add,
    /// Remove machines from the machine group (`delete`).
    Delete,
}

impl MachineGroupMachineAction {
    /// Returns the wire query value for this action.
    pub fn as_str(&self) -> &'static str {
        match self {
            MachineGroupMachineAction::Add => "add",
            MachineGroupMachineAction::Delete => "delete",
        }
    }
}

#[cfg(test)]
mod tests {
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
}
