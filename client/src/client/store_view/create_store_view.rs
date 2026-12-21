use super::*;
use crate::RequestErrorKind;
use serde::Serialize;

impl crate::client::Client {
    /// Create a new StoreView (dataset) in a project.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project
    /// * `name` - The name of the StoreView to create
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// use aliyun_log_rust_sdk::StoreViewStore;
    ///
    /// client
    ///     .create_store_view("my-project", "my_storeview")
    ///     .store_type("logstore")
    ///     .stores(vec![StoreViewStore::new("my-project", "my-logstore")])
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_store_view(
        &self,
        project: impl AsRef<str>,
        name: impl AsRef<str>,
    ) -> CreateStoreViewRequestBuilder {
        CreateStoreViewRequestBuilder {
            project: project.as_ref().to_string(),
            handle: self.handle.clone(),
            name: name.as_ref().to_string(),
            store_type: None,
            stores: None,
        }
    }
}

pub struct CreateStoreViewRequestBuilder {
    project: String,
    handle: HandleRef,
    name: String,
    store_type: Option<String>,
    stores: Option<Vec<StoreViewStore>>,
}

impl CreateStoreViewRequestBuilder {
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

    pub(crate) fn build(self) -> BuildResult<CreateStoreViewRequest> {
        check_required!(("store_type", self.store_type), ("stores", self.stores));
        Ok((
            self.handle,
            CreateStoreViewRequest {
                project: self.project,
                name: self.name,
                store_type: self.store_type.unwrap(),
                stores: self.stores.unwrap(),
            },
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct CreateStoreViewRequest {
    #[serde(skip_serializing)]
    project: String,

    name: String,

    #[serde(rename = "storeType")]
    store_type: String,

    stores: Vec<StoreViewStore>,
}

impl Request for CreateStoreViewRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    const CONTENT_TYPE: Option<http::HeaderValue> = Some(LOG_JSON);
    type ResponseBody = ();

    fn project(&self) -> Option<&str> {
        Some(&self.project)
    }

    fn path(&self) -> &str {
        "/storeviews"
    }

    fn body(&self) -> crate::Result<Option<bytes::Bytes>, RequestError> {
        let json = serde_json::to_string(&self).map_err(RequestErrorKind::JsonEncode)?;
        Ok(Some(bytes::Bytes::from(json)))
    }
}
