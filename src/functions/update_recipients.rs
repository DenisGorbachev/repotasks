use crate::{FNOX_CONFIG, ReadFnoxDocumentError, get_test_age_recipients_mut, push_unique_toml_string, read_fnox_document};
use age::pq::Identity;
use errgonomic::handle;
use thiserror::Error;
use xshell::Shell;

pub fn update_recipients(sh: &Shell, identity: &Identity) -> Result<(), UpdateRecipientsError> {
    use UpdateRecipientsError::*;
    let recipient = identity.to_public().to_string();
    let mut doc = handle!(read_fnox_document(sh), ReadFnoxDocumentFailed);
    let added = get_test_age_recipients_mut(&mut doc).is_some_and(|recipients| push_unique_toml_string(recipients, &recipient));
    if added {
        handle!(sh.write_file(FNOX_CONFIG, doc.to_string()), WriteFileFailed);
    }
    Ok(())
}

#[derive(Error, Debug)]
pub enum UpdateRecipientsError {
    #[error("failed to read the test age recipients")]
    ReadFnoxDocumentFailed { source: ReadFnoxDocumentError },
    #[error("failed to write '{FNOX_CONFIG}'")]
    WriteFileFailed { source: xshell::Error },
}
