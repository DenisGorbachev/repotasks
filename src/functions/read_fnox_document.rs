use crate::FNOX_CONFIG;
use errgonomic::{handle, map_err};
use thiserror::Error;
use toml_edit::{DocumentMut, TomlError};
use xshell::Shell;

pub fn read_fnox_document(sh: &Shell) -> Result<DocumentMut, ReadFnoxDocumentError> {
    use ReadFnoxDocumentError::*;
    let contents = handle!(sh.read_file(FNOX_CONFIG), ReadFileFailed);
    map_err!(contents.parse::<DocumentMut>(), ParseFailed, contents)
}

#[derive(Error, Debug)]
pub enum ReadFnoxDocumentError {
    #[error("failed to read '{FNOX_CONFIG}'")]
    ReadFileFailed { source: xshell::Error },
    #[error("failed to parse '{FNOX_CONFIG}'")]
    ParseFailed { source: Box<TomlError>, contents: String },
}
