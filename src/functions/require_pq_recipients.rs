use crate::{FNOX_CONFIG, ReadFnoxDocumentError, get_test_age_recipients_mut, read_fnox_document};
use age::pq::Recipient;
use errgonomic::{handle, handle_bool};
use thiserror::Error;
use toml_edit::Value;
use xshell::Shell;

pub fn require_pq_recipients(sh: &Shell) -> Result<(), RequirePqRecipientsError> {
    use RequirePqRecipientsError::*;
    let mut doc = handle!(read_fnox_document(sh), ReadFnoxDocumentFailed);
    let recipients: Vec<String> = get_test_age_recipients_mut(&mut doc)
        .into_iter()
        .flat_map(|recipients| recipients.iter())
        .filter_map(Value::as_str)
        .filter(|recipient| recipient.parse::<Recipient>().is_err())
        .map(String::from)
        .collect();
    handle_bool!(!recipients.is_empty(), RecipientsInvalid, recipients);
    Ok(())
}

#[derive(Error, Debug)]
pub enum RequirePqRecipientsError {
    #[error("failed to read the test age recipients")]
    ReadFnoxDocumentFailed { source: ReadFnoxDocumentError },
    #[error("age cannot combine a post-quantum CI key with these test age recipients in '{FNOX_CONFIG}': {recipients}", recipients = recipients.join(", "))]
    RecipientsInvalid { recipients: Vec<String> },
}
