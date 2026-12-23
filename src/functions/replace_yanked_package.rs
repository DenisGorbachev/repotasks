use crate::{PackageId, update_target_sets};
use cargo_lock::Lockfile;
use errgonomic::{ErrVec, handle, handle_bool};
use std::path::{Path, PathBuf};
use thiserror::Error;
use xshell::{Shell, cmd};

pub fn replace_yanked_package(sh: &Shell, manifest_path: &Path, yanked: PackageId) -> Result<(), ReplaceYankedPackageError> {
    use ReplaceYankedPackageError::*;
    let lockfile_path = manifest_path.with_file_name("Cargo.lock");
    let lockfile = handle!(Lockfile::load(&lockfile_path), LockfileLoadFailed, lockfile_path);
    if !lockfile
        .packages
        .iter()
        .any(|package| PackageId::from(package) == yanked)
    {
        return Ok(());
    }
    let attempts = update_target_sets(&lockfile.packages, yanked.clone())
        .flat_map(|targets| [None, Some("--recursive")].map(|recursive| (recursive, targets.clone())))
        .collect::<Vec<_>>();
    let errors = attempts
        .iter()
        .map(|(recursive, targets)| {
            let specs = targets.iter().map(PackageId::to_string);
            cmd!(sh, "cargo update {recursive...} --manifest-path {manifest_path} {specs...}").run()
        })
        .map_while(Result::err)
        .collect::<Vec<_>>();
    handle_bool!(errors.len() == attempts.len(), CargoUpdateFailed, source: errors, yanked);
    Ok(())
}

#[derive(Error, Debug)]
pub enum ReplaceYankedPackageError {
    #[error("failed to load '{}'", lockfile_path.display())]
    LockfileLoadFailed { source: cargo_lock::Error, lockfile_path: PathBuf },
    #[error("failed to replace yanked package '{yanked}'; if no compatible version of it or its dependents is available, add it to `workspace.metadata.yanked.allow` in Cargo.toml")]
    CargoUpdateFailed { source: ErrVec<xshell::Error>, yanked: PackageId },
}
