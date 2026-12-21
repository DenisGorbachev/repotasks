use crate::AgeIdentity::*;
use crate::{FNOX_AGE_KEY, GithubRepo, GithubRepoSecretNamesError, OpItemAgeIdentityError, OpVault, OpVaultCreatePasswordItemError, OpVaultFindItemError, OpVaultRenameItemError};
use age::pq::Identity;
use errgonomic::{handle, handle_bool};
use thiserror::Error;
use xshell::Shell;

pub fn get_or_create_ci_age_identity(sh: &Shell, vault: &OpVault, repo: &GithubRepo) -> Result<Identity, GetOrCreateCiAgeIdentityError> {
    use GetOrCreateCiAgeIdentityError::*;
    let url = repo.0.as_str();
    let title = url.strip_prefix("https://").unwrap_or(url);
    let legacy_title = format!("{title} (legacy)");
    match handle!(vault.find_item(sh, title), FindItemFailed) {
        Some(item) => match handle!(item.age_identity(), AgeIdentityFailed) {
            Pq(identity) => return Ok(identity),
            X25519(_) => handle!(vault.rename_item(sh, &item.id, &legacy_title), RenameItemFailed, legacy_title),
        },
        None => {
            let names = handle!(repo.secret_names(sh), SecretNamesFailed);
            if names.iter().any(|name| name == FNOX_AGE_KEY) {
                let legacy_item = handle!(vault.find_item(sh, &legacy_title), FindLegacyItemFailed, legacy_title);
                handle_bool!(legacy_item.is_none(), ItemNotFound, title, legacy_title);
            }
        }
    }
    let identity = Identity::generate();
    handle!(vault.create_password_item(sh, title, &identity.to_string()), CreatePasswordItemFailed);
    Ok(identity)
}

#[derive(Error, Debug)]
pub enum GetOrCreateCiAgeIdentityError {
    #[error("failed to find the 1Password item")]
    FindItemFailed { source: OpVaultFindItemError },
    #[error("failed to read the CI age key from the 1Password item")]
    AgeIdentityFailed { source: OpItemAgeIdentityError },
    #[error("failed to move the X25519 CI age key to 1Password item '{legacy_title}'")]
    RenameItemFailed { source: OpVaultRenameItemError, legacy_title: String },
    #[error("failed to read the GitHub secret names")]
    SecretNamesFailed { source: GithubRepoSecretNamesError },
    #[error("failed to find 1Password item '{legacy_title}'")]
    FindLegacyItemFailed { source: OpVaultFindItemError, legacy_title: String },
    #[error("GitHub already has {FNOX_AGE_KEY}, but 1Password has neither item '{title}' nor item '{legacy_title}'; restore the item before retrying")]
    ItemNotFound { title: String, legacy_title: String },
    #[error("failed to store a new CI age key in 1Password")]
    CreatePasswordItemFailed { source: OpVaultCreatePasswordItemError },
}
