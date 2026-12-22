use getset::Getters;
use serde::{Deserialize, Serialize};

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

/// Per-store error returned when getting index configurations for a StoreView.
#[derive(Debug, Clone, Getters, Deserialize, PartialEq, Eq)]
#[getset(get = "pub")]
pub struct StoreViewError {
    /// Project name of the failing store
    project: String,

    /// Logstore or MetricStore name
    logstore: String,

    /// HTTP-style status code reported for the store
    status: i32,

    /// Error message
    message: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::Request;
    use crate::response::FromHttpResponse;
    use http::HeaderMap;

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

        // 6. get_store_view_index
        let (_, idx_req) = client
            .get_store_view_index("my-proj", "sv_1")
            .build()
            .unwrap();
        assert_eq!(GetStoreViewIndexRequest::HTTP_METHOD, http::Method::GET);
        assert_eq!(idx_req.path(), "/storeviews/sv_1/index");
        let idx_resp = parse_response::<GetStoreViewIndexResponse>(
            br#"{
                    "indexes": [{
                        "project": "p1",
                        "logstore": "ls1",
                        "index": {
                            "line": {"caseSensitive": false, "chn": false, "token": [",", " "]},
                            "scan_index": false
                        }
                    }],
                    "storeViewErrors": [{
                        "project": "p2",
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
        assert_eq!(errs[0].project(), "p2");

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
        assert!(null_idx_resp.indexes().as_ref().unwrap()[0]
            .index()
            .is_none());
        assert!(null_idx_resp.store_view_errors().is_none());
    }
}
