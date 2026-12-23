use crate::{FromStrForPackageIdError, PackageId};
use errgonomic::{ErrVec, handle, handle_iter};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs::read_to_string;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub fn read_yanked_allowlist(manifest_path: &Path) -> Result<BTreeSet<PackageId>, ReadYankedAllowlistError> {
    use ReadYankedAllowlistError::*;
    let contents = handle!(read_to_string(manifest_path), ReadToStringFailed, manifest_path: manifest_path.to_owned());
    let manifest = handle!(toml::from_str::<Value>(&contents), FromStrFailed, manifest_path: manifest_path.to_owned(), contents);
    let allowlist = manifest
        .pointer("/workspace/metadata/yanked/allow")
        .map(Vec::<String>::deserialize)
        .transpose();
    let allowlist = handle!(allowlist, DeserializeFailed, manifest_path: manifest_path.to_owned());
    let ids = allowlist
        .unwrap_or_default()
        .into_iter()
        .map(|id| id.parse::<PackageId>());
    let ids = handle_iter!(ids, PackageIdParseFailed, manifest_path: manifest_path.to_owned());
    Ok(ids.into_iter().collect())
}

#[derive(Error, Debug)]
pub enum ReadYankedAllowlistError {
    #[error("failed to read '{}'", manifest_path.display())]
    ReadToStringFailed { source: io::Error, manifest_path: PathBuf },
    #[error("failed to parse '{}'", manifest_path.display())]
    FromStrFailed { source: Box<toml::de::Error>, manifest_path: PathBuf, contents: String },
    #[error("failed to parse 'workspace.metadata.yanked.allow' in '{}'", manifest_path.display())]
    DeserializeFailed { source: serde_json::Error, manifest_path: PathBuf },
    #[error("failed to parse {len} package IDs in 'workspace.metadata.yanked.allow' in '{}'", manifest_path.display(), len = source.len())]
    PackageIdParseFailed { source: ErrVec<FromStrForPackageIdError>, manifest_path: PathBuf },
}
