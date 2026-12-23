use semver::Version;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct IndexVersion {
    pub vers: Version,
    pub yanked: bool,
}
