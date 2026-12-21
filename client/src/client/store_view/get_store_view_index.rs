use super::*;
use crate::ResponseResult;
use getset::Getters;
use serde::{Deserialize, Deserializer};

impl crate::client::Client {
    /// Get index configurations for all Logstores in a StoreView.
    ///
    /// Only StoreViews with `storeType = "logstore"` support this operation.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the StoreView
    /// * `name` - The name of the StoreView
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .get_store_view_index("my-project", "my_storeview")
    ///     .send()
    ///     .await?;
    /// if let Some(indexes) = resp.get_body().indexes() {
    ///     for item in indexes {
    ///         println!("Store: {}/{}", item.project(), item.logstore());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_store_view_index(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> GetStoreViewIndexRequestBuilder {
        GetStoreViewIndexRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/storeviews/{}/index", name.as_ref()),
            handle: self.handle.clone(),
        }
    }
}

pub struct GetStoreViewIndexRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl GetStoreViewIndexRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<GetStoreViewIndexResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<GetStoreViewIndexRequest> {
        Ok((
            self.handle,
            GetStoreViewIndexRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

pub(crate) struct GetStoreViewIndexRequest {
    project: String,
    path: String,
}

impl Request for GetStoreViewIndexRequest {
    type ResponseBody = GetStoreViewIndexResponse;
    const HTTP_METHOD: http::Method = http::Method::GET;

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Index configuration for a Logstore within a StoreView
#[derive(Debug, Getters)]
#[getset(get = "pub")]
pub struct StoreViewIndex {
    /// Project name of the Logstore
    project: String,

    /// Logstore name
    logstore: String,

    /// Index configuration of the Logstore
    index: Option<Index>,
}

impl<'de> Deserialize<'de> for StoreViewIndex {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawStoreViewIndex {
            project: Option<String>,
            #[serde(rename = "projectName")]
            project_name: Option<String>,
            logstore: String,
            index: Option<Index>,
        }

        let raw = RawStoreViewIndex::deserialize(deserializer)?;
        let project = raw
            .project
            .filter(|s| !s.is_empty())
            .or_else(|| raw.project_name.filter(|s| !s.is_empty()))
            .ok_or_else(|| serde::de::Error::missing_field("project"))?;
        Ok(Self {
            project,
            logstore: raw.logstore,
            index: raw.index,
        })
    }
}

/// Response containing index configurations for stores in a StoreView
#[derive(Debug, Getters, Deserialize)]
#[getset(get = "pub")]
pub struct GetStoreViewIndexResponse {
    /// Index configurations of individual Logstores in the StoreView
    indexes: Option<Vec<StoreViewIndex>>,

    /// Per-store errors encountered while collecting indexes
    #[serde(rename = "storeViewErrors")]
    store_view_errors: Option<Vec<StoreViewError>>,
}

impl FromHttpResponse for GetStoreViewIndexResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        parse_json_response(body.as_ref(), http_headers)
    }
}
