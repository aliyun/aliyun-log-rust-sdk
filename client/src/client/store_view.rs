use getset::Getters;
use serde::{Deserialize, Deserializer, Serialize};

use super::*;

mod create_store_view;
pub use create_store_view::*;

mod get_store_view;
pub use get_store_view::*;

mod update_store_view;
pub use update_store_view::*;

mod delete_store_view;
pub use delete_store_view::*;

mod list_store_views;
pub use list_store_views::*;

mod get_store_view_index;
pub use get_store_view_index::*;

/// A Logstore or MetricStore entry inside a StoreView.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoreViewStore {
    /// Name of the project containing the store
    pub project: String,

    /// Name of the Logstore or MetricStore
    #[serde(rename = "storeName")]
    pub store_name: String,

    /// Optional search query filter applied to this store
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}

impl StoreViewStore {
    /// Create a new [`StoreViewStore`].
    pub fn new(project: impl Into<String>, store_name: impl Into<String>) -> Self {
        Self {
            project: project.into(),
            store_name: store_name.into(),
            query: None,
        }
    }

    /// Set a query filter for this store.
    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }
}

/// Per-store error returned when querying a StoreView or its index.
#[derive(Debug, Clone, Default, Getters, PartialEq, Eq)]
#[getset(get = "pub")]
pub struct StoreViewError {
    /// Project name of the failing store
    project_name: String,

    /// Logstore or MetricStore name
    logstore: String,

    /// HTTP-style status code reported for the store
    status: i32,

    /// Error message
    message: String,
}

impl<'de> Deserialize<'de> for StoreViewError {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawStoreViewError {
            project: Option<String>,
            #[serde(rename = "projectName")]
            project_name: Option<String>,
            logstore: String,
            status: i32,
            message: String,
        }

        let raw = RawStoreViewError::deserialize(deserializer)?;
        let project_name = raw
            .project_name
            .filter(|s| !s.is_empty())
            .or_else(|| raw.project.filter(|s| !s.is_empty()))
            .ok_or_else(|| serde::de::Error::missing_field("projectName"))?;
        Ok(Self {
            project_name,
            logstore: raw.logstore,
            status: raw.status,
            message: raw.message,
        })
    }
}
