use crate::{IndexVersion, PackageId, is_transient_http_error, sparse_index_path};
use cargo_lock::{Package, SourceId};
use core::convert::Infallible;
use core::num::NonZeroUsize;
use errgonomic::{ErrVec, handle, handle_iter, handle_opt};
use futures::{StreamExt, TryStreamExt, stream};
use reqwest::{Client, Response};
use retry_please::{FixedDelay, FixedDelayOnErrorError, RetryAsyncError, retry_async};
use semver::Version;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;
use url::Url;

#[derive(Debug)]
pub struct SparseIndex {
    pub client: Client,
    pub url: Url,
    pub concurrency: NonZeroUsize,
    pub retry: FixedDelay,
}

impl SparseIndex {
    pub async fn yanked_packages(&self, packages: &[Package]) -> Result<BTreeSet<PackageId>, SparseIndexYankedPackagesError> {
        use SparseIndexYankedPackagesError::*;
        let versions = packages
            .iter()
            .filter(|package| {
                package
                    .source
                    .as_ref()
                    .is_some_and(SourceId::is_default_registry)
            })
            .fold(BTreeMap::<&str, BTreeSet<&Version>>::new(), |mut versions, package| {
                versions
                    .entry(package.name.as_str())
                    .or_default()
                    .insert(&package.version);
                versions
            });
        let yanked = stream::iter(versions)
            .map(|(name, versions)| self.yanked_versions(name, versions))
            .buffer_unordered(self.concurrency.get())
            .try_collect::<Vec<_>>()
            .await;
        let yanked = handle!(yanked, YankedVersionsFailed);
        Ok(yanked.into_iter().flatten().collect())
    }

    pub async fn yanked_versions(&self, name: &str, versions: BTreeSet<&Version>) -> Result<Vec<PackageId>, SparseIndexYankedVersionsError> {
        use SparseIndexYankedVersionsError::*;
        let path = handle_opt!(sparse_index_path(name), SparseIndexPathNotFound, name: name.to_owned());
        let url = handle!(Url::parse(&format!("{}/{path}", self.url.as_str().trim_end_matches('/'))), ParseFailed, path);
        let mut delay = self
            .retry
            .on_error(async |_: &reqwest::Error| Ok::<_, Infallible>(()));
        let text = retry_async(
            async || match self
                .client
                .get(url.as_str())
                .send()
                .await
                .and_then(Response::error_for_status)
            {
                Ok(response) => response.text().await,
                Err(error) => Err(error),
            },
            async |error: &reqwest::Error| if is_transient_http_error(error) { delay(error).await } else { Ok(false) },
        )
        .await;
        let text = handle!(text, GetFailed, url);
        let entries = text.lines().map(serde_json::from_str::<IndexVersion>);
        let entries = handle_iter!(entries, FromStrFailed, url);
        let yanked = entries
            .into_iter()
            .filter(|entry| entry.yanked && versions.contains(&entry.vers))
            .map(|entry| PackageId {
                name: name.to_owned(),
                version: entry.vers,
            })
            .collect();
        Ok(yanked)
    }
}

#[derive(Error, Debug)]
pub enum SparseIndexYankedPackagesError {
    #[error("failed to fetch the yanked versions of a crate")]
    YankedVersionsFailed { source: SparseIndexYankedVersionsError },
}

#[derive(Error, Debug)]
pub enum SparseIndexYankedVersionsError {
    #[error("crate name '{name}' has no sparse index path")]
    SparseIndexPathNotFound { name: String },
    #[error("failed to build the sparse index URL for '{path}'")]
    ParseFailed { source: url::ParseError, path: String },
    #[error("failed to fetch '{url}'")]
    GetFailed { source: RetryAsyncError<reqwest::Error, FixedDelayOnErrorError<Infallible>>, url: Url },
    #[error("failed to parse {len} index entries from '{url}'", len = source.len())]
    FromStrFailed { source: ErrVec<serde_json::Error>, url: Url },
}
