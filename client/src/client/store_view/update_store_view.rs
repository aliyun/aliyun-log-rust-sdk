use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Update an existing StoreView configuration.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the StoreView
    /// * `name` - The name of the StoreView to update
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use aliyun_log_rust_sdk::StoreViewStore;
    ///
    /// client
    ///     .update_store_view("my-project", "my_storeview")
    ///     .store_type("logstore")
    ///     .stores(vec![StoreViewStore::new("my-project", "other-logstore")])
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_store_view(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> UpdateStoreViewRequestBuilder {
        UpdateStoreViewRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/storeviews/{}", name.as_ref()),
            handle: self.handle.clone(),
            store_type: None,
            stores: None,
        }
    }
}

pub struct UpdateStoreViewRequestBuilder {
    project: String,
    path: String,
    handle: HandleRef,
    store_type: Option<String>,
    stores: Option<Vec<StoreViewStore>>,
}

impl UpdateStoreViewRequestBuilder {
    /// Set the StoreView store type (required).
    ///
    /// Valid values: `"logstore"` or `"metricstore"`.
    pub fn store_type(mut self, store_type: impl Into<String>) -> Self {
        self.store_type = Some(store_type.into());
        self
    }

    /// Set the list of Logstores or MetricStores included in the StoreView (required).
    pub fn stores(mut self, stores: Vec<StoreViewStore>) -> Self {
        self.stores = Some(stores);
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<()> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<UpdateStoreViewRequest> {
        check_required!(("store_type", self.store_type), ("stores", self.stores));
        Ok((
            self.handle,
            UpdateStoreViewRequest {
                project: self.project,
                path: self.path,
                store_type: self.store_type.unwrap(),
                stores: self.stores.unwrap(),
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct UpdateStoreViewRequest {
    #[serde(skip_serializing)]
    project: String,

    #[serde(skip_serializing)]
    path: String,

    #[serde(rename = "storeType")]
    store_type: String,

    stores: Vec<StoreViewStore>,
}

impl Request for UpdateStoreViewRequest {
    const HTTP_METHOD: http::Method = http::Method::PUT;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
