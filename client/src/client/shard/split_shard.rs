use super::*;
use crate::ResponseResult;
use getset::Getters;

impl crate::client::Client {
    /// Split a readwrite shard into multiple shards.
    ///
    /// Splits the specified `readwrite` shard at a given MD5 key or evenly into
    /// `shard_count` new shards. After splitting, the original shard becomes `readonly`
    /// and new `readwrite` shards are created.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the logstore
    /// * `logstore` - The name of the logstore containing the shard
    /// * `shard_id` - The ID of the shard to split
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .split_shard("my-project", "my-logstore", 0)
    ///     .shard_count(2)
    ///     .send()
    ///     .await?;
    ///
    /// for shard in resp.get_body().shards() {
    ///     println!("Shard ID: {}, Status: {}", shard.shard_id(), shard.status());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn split_shard(
        &self,
        project: impl AsRef<str>,
        logstore: impl AsRef<str>,
        shard_id: i32,
    ) -> SplitShardRequestBuilder {
        SplitShardRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/logstores/{}/shards/{}", logstore.as_ref(), shard_id),
            handle: self.handle.clone(),
            key: None,
            shard_count: None,
        }
    }
}

pub struct SplitShardRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
    key: Option<String>,
    shard_count: Option<i32>,
}

impl SplitShardRequestBuilder {
    /// Optional, the MD5 split key position strictly within `(inclusiveBeginKey, exclusiveEndKey)`.
    ///
    /// Specify at most one of `key` and `shard_count`.
    pub fn key<T: Into<String>>(mut self, key: T) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Optional, the number of new shards generated after splitting (default 2 on server).
    ///
    /// Specify at most one of `key` and `shard_count`.
    pub fn shard_count(mut self, shard_count: i32) -> Self {
        self.shard_count = Some(shard_count);
        self
    }

    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<SplitShardResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<SplitShardRequest> {
        Ok((
            self.handle,
            SplitShardRequest {
                project: self.project,
                path: self.path,
                key: self.key,
                shard_count: self.shard_count,
            },
        ))
    }
}

#[derive(Debug, Getters, Default)]
pub struct SplitShardResponse {
    /// Shards returned by the split operation (typically the original shard and newly created shards).
    #[getset(get = "pub")]
    shards: Vec<list_shards_models::Shard>,
}

impl FromHttpResponse for SplitShardResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        let shards: Vec<list_shards_models::Shard> =
            parse_json_response(body.as_ref(), http_headers)?;
        Ok(SplitShardResponse { shards })
    }
}

pub(crate) struct SplitShardRequest {
    project: String,
    path: String,
    key: Option<String>,
    shard_count: Option<i32>,
}

impl Request for SplitShardRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    type ResponseBody = SplitShardResponse;

    fn project(&self) -> Option<&str> {
        Some(self.project.as_str())
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        let mut params = vec![("action".to_string(), "split".to_string())];
        if let Some(ref key) = self.key {
            params.push(("key".to_string(), key.clone()));
        }
        if let Some(shard_count) = self.shard_count {
            params.push(("shardCount".to_string(), shard_count.to_string()));
        }
        Some(params)
    }
}
