use crate::{PackageId, ReadYankedAllowlistError, ReplaceYankedPackageError, SparseIndex, SparseIndexYankedPackagesError, read_yanked_allowlist, replace_yanked_package};
use cargo_lock::Lockfile;
use clap::Parser;
use core::num::NonZeroUsize;
use core::time::Duration;
use errgonomic::{ErrVec, handle, handle_bool, handle_iter};
use reqwest::Client;
use retry_please::FixedDelay;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;
use thiserror::Error;
use url::Url;
use xshell::Shell;

#[derive(Parser, Clone, Debug)]
#[command(flatten_help = true)]
pub struct FixYankedCommand {
    /// Fail instead of replacing the yanked packages.
    #[arg(long)]
    check: bool,

    #[arg(long, default_value = "Cargo.toml")]
    manifest_path: PathBuf,

    /// Sparse index of crates.io or its mirror.
    #[arg(long, default_value = "https://index.crates.io/")]
    index_url: Url,

    /// Maximum number of concurrent index requests.
    #[arg(long, default_value = "32")]
    concurrency: NonZeroUsize,

    /// Timeout of each index request in seconds.
    #[arg(long, default_value = "30")]
    timeout_secs: u64,

    /// Number of retries of each index request after a transient error.
    #[arg(long, default_value = "3")]
    retries: u64,

    /// Delay before each retry in seconds.
    #[arg(long, default_value = "1")]
    retry_delay_secs: u64,
}

impl FixYankedCommand {
    pub async fn run(self) -> Result<ExitCode, FixYankedCommandRunError> {
        use FixYankedCommandRunError::*;
        let Self {
            check,
            manifest_path,
            index_url,
            concurrency,
            timeout_secs,
            retries,
            retry_delay_secs,
        } = self;
        let lockfile_path = manifest_path.with_file_name("Cargo.lock");
        let lockfile = handle!(Lockfile::load(&lockfile_path), LockfileLoadFailed, lockfile_path);
        let allowlist = handle!(read_yanked_allowlist(&manifest_path), ReadYankedAllowlistFailed);
        let client = Client::builder()
            .user_agent(concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(timeout_secs))
            .build();
        let client = handle!(client, ClientBuildFailed);
        let index = SparseIndex {
            client,
            url: index_url,
            concurrency,
            retry: FixedDelay {
                count: retries,
                delay: Duration::from_secs(retry_delay_secs),
            },
        };
        let mut yanked = handle!(index.yanked_packages(&lockfile.packages).await, YankedPackagesFailed);
        yanked.retain(|id| !allowlist.contains(id));
        if yanked.is_empty() {
            return Ok(ExitCode::SUCCESS);
        }
        handle_bool!(check, LockfileInvalid, yanked);
        let sh = handle!(Shell::new(), ShellNewFailed);
        let results = yanked
            .into_iter()
            .map(|id| replace_yanked_package(&sh, &manifest_path, id));
        handle_iter!(results, ReplaceYankedPackageFailed);
        Ok(ExitCode::SUCCESS)
    }
}

#[derive(Error, Debug)]
pub enum FixYankedCommandRunError {
    #[error("failed to load '{}'", lockfile_path.display())]
    LockfileLoadFailed { source: cargo_lock::Error, lockfile_path: PathBuf },
    #[error("failed to read the allowlist of yanked packages")]
    ReadYankedAllowlistFailed { source: ReadYankedAllowlistError },
    #[error("failed to build an HTTP client")]
    ClientBuildFailed { source: reqwest::Error },
    #[error("failed to find the yanked packages")]
    YankedPackagesFailed { source: SparseIndexYankedPackagesError },
    #[error("Cargo.lock contains yanked packages: {}; run `repotasks fix-yanked` or add them to `workspace.metadata.yanked.allow` in Cargo.toml", yanked.iter().map(PackageId::to_string).collect::<Vec<_>>().join(", "))]
    LockfileInvalid { yanked: BTreeSet<PackageId> },
    #[error("failed to create a shell")]
    ShellNewFailed { source: xshell::Error },
    #[error("failed to replace {len} yanked packages", len = source.len())]
    ReplaceYankedPackageFailed { source: ErrVec<ReplaceYankedPackageError> },
}
