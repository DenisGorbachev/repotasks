use cargo_lock::{Dependency, Package};
use core::fmt::{self, Display, Formatter};
use core::str::FromStr;
use errgonomic::{handle, handle_opt};
use semver::Version;
use thiserror::Error;

#[derive(Ord, PartialOrd, Eq, PartialEq, Hash, Clone, Debug)]
pub struct PackageId {
    pub name: String,
    pub version: Version,
}

impl Display for PackageId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.name, self.version)
    }
}

impl FromStr for PackageId {
    type Err = FromStrForPackageIdError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        use FromStrForPackageIdError::*;
        let (name, version) = handle_opt!(input.split_once('@'), SeparatorNotFound, input: input.to_owned());
        let version = handle!(Version::parse(version), VersionParseFailed, input: input.to_owned());
        Ok(Self {
            name: name.to_owned(),
            version,
        })
    }
}

impl From<&Package> for PackageId {
    fn from(package: &Package) -> Self {
        Self {
            name: package.name.to_string(),
            version: package.version.clone(),
        }
    }
}

impl From<&Dependency> for PackageId {
    fn from(dependency: &Dependency) -> Self {
        Self {
            name: dependency.name.to_string(),
            version: dependency.version.clone(),
        }
    }
}

#[derive(Error, Debug)]
pub enum FromStrForPackageIdError {
    #[error("package ID '{input}' must have the 'name@version' format")]
    SeparatorNotFound { input: String },
    #[error("failed to parse the version of package ID '{input}'")]
    VersionParseFailed { source: semver::Error, input: String },
}
