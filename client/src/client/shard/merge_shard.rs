use super::*;
use crate::ResponseResult;
use getset::Getters;

impl crate::client::Client {
    /// Merge two adjacent readwrite shards.
    ///
    /// Merges the specified shard with the adjacent shard to its right. After merging,
    /// the original shards become `readonly` and a new `readwrite` shard is created.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project containing the logstore
    /// * `logstore` - The name of the logstore containing the shard
    /// * `shard_id` - The ID of the left shard to merge
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: aliyun_log_rust_sdk::Client) -> Result<(), aliyun_log_rust_sdk::Error> {
    /// let resp = client
    ///     .merge_shard("my-project", "my-logstore", 0)
    ///     .send()
    ///     .await?;
    ///
    /// for shard in resp.get_body().shards() {
    ///     println!("Shard ID: {}, Status: {}", shard.shard_id(), shard.status());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn merge_shard(
        &self,
        project: impl AsRef<str>,
        logstore: impl AsRef<str>,
        shard_id: i32,
    ) -> MergeShardRequestBuilder {
        MergeShardRequestBuilder {
            project: project.as_ref().to_string(),
            path: format!("/logstores/{}/shards/{}", logstore.as_ref(), shard_id),
            handle: self.handle.clone(),
        }
    }
}

pub struct MergeShardRequestBuilder {
    handle: HandleRef,
    project: String,
    path: String,
}

impl MergeShardRequestBuilder {
    #[must_use = "the result future must be awaited"]
    pub fn send(self) -> ResponseResultBoxFuture<MergeShardResponse> {
        Box::pin(async move {
            let (handle, request) = self.build()?;
            handle.send(request).await
        })
    }

    pub(crate) fn build(self) -> BuildResult<MergeShardRequest> {
        Ok((
            self.handle,
            MergeShardRequest {
                project: self.project,
                path: self.path,
            },
        ))
    }
}

#[derive(Debug, Getters, Default)]
pub struct MergeShardResponse {
    /// Shards returned by the merge operation (typically the merged shard and the two original shards).
    #[getset(get = "pub")]
    shards: Vec<list_shards_models::Shard>,
}

impl FromHttpResponse for MergeShardResponse {
    fn try_from(body: bytes::Bytes, http_headers: &http::HeaderMap) -> ResponseResult<Self> {
        let shards: Vec<list_shards_models::Shard> =
            parse_json_response(body.as_ref(), http_headers)?;
        Ok(MergeShardResponse { shards })
    }
}

pub(crate) struct MergeShardRequest {
    project: String,
    path: String,
}

impl Request for MergeShardRequest {
    const HTTP_METHOD: http::Method = http::Method::POST;
    type ResponseBody = MergeShardResponse;

    fn project(&self) -> Option<&str> {
        Some(self.project.as_str())
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn query_params(&self) -> Option<Vec<(String, String)>> {
        Some(vec![("action".to_string(), "merge".to_string())])
    }
}
