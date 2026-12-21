use crate::{AgeIdentity, FromStrForAgeIdentityError, OpItemField};
use errgonomic::{handle_opt, map_err};
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct OpItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub fields: Vec<OpItemField>,
}

impl OpItem {
    pub fn age_identity(&self) -> Result<AgeIdentity, OpItemAgeIdentityError> {
        use OpItemAgeIdentityError::*;
        let title = &self.title;
        let passwords: Vec<&OpItemField> = self
            .fields
            .iter()
            .filter(|field| field.label.as_deref() == Some("password"))
            .collect();
        let [password] = passwords.as_slice() else {
            return Err(PasswordCountInvalid {
                title: title.into(),
                count: passwords.len(),
            });
        };
        let password = handle_opt!(password.value.as_ref(), PasswordNotFound, title);
        map_err!(password.expose_secret().trim().parse::<AgeIdentity>(), ParseFailed, title)
    }
}

#[derive(Error, Debug)]
pub enum OpItemAgeIdentityError {
    #[error("1Password item '{title}' has {count} password fields instead of one")]
    PasswordCountInvalid { title: String, count: usize },
    #[error("the password field of 1Password item '{title}' is empty")]
    PasswordNotFound { title: String },
    #[error("the password of 1Password item '{title}' is not a native age private key")]
    ParseFailed { source: FromStrForAgeIdentityError, title: String },
}
