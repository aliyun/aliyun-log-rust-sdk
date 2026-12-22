use super::*;

mod split_shard;
pub use split_shard::*;

mod merge_shard;
pub use merge_shard::*;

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

    fn parse_response<T: FromHttpResponse>(payload: &'static [u8]) -> T {
        <T as FromHttpResponse>::try_from(bytes::Bytes::from_static(payload), &HeaderMap::new())
            .unwrap()
    }

    #[test]
    fn test_split_and_merge_shard() {
        let client = test_client();

        let (_, split_by_key_req) = client
            .split_shard("my-proj", "my-logstore", 0)
            .key("80000000000000000000000000000000")
            .build()
            .unwrap();
        assert_eq!(SplitShardRequest::HTTP_METHOD, http::Method::POST);
        assert_eq!(split_by_key_req.project(), Some("my-proj"));
        assert_eq!(split_by_key_req.path(), "/logstores/my-logstore/shards/0");
        assert_eq!(
            split_by_key_req.query_params(),
            Some(vec![
                ("action".to_string(), "split".to_string()),
                (
                    "key".to_string(),
                    "80000000000000000000000000000000".to_string()
                ),
            ])
        );

        let (_, split_by_count_req) = client
            .split_shard("my-proj", "my-logstore", 0)
            .shard_count(2)
            .build()
            .unwrap();
        assert_eq!(SplitShardRequest::HTTP_METHOD, http::Method::POST);
        assert_eq!(split_by_count_req.project(), Some("my-proj"));
        assert_eq!(split_by_count_req.path(), "/logstores/my-logstore/shards/0");
        assert_eq!(
            split_by_count_req.query_params(),
            Some(vec![
                ("action".to_string(), "split".to_string()),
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
}
