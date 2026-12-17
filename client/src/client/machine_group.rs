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
