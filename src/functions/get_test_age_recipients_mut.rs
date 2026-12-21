use crate::{TEST_PROFILE, get_toml_item_mut};
use toml_edit::{Array, DocumentMut, Item};

pub fn get_test_age_recipients_mut(doc: &mut DocumentMut) -> Option<&mut Array> {
    let has_test_age = get_toml_item_mut(doc.as_item_mut(), ["profiles", TEST_PROFILE, "providers", "age"]).is_some();
    let path: &[&str] = if has_test_age {
        &["profiles", TEST_PROFILE, "providers", "age", "recipients"]
    } else {
        &["providers", "age", "recipients"]
    };
    get_toml_item_mut(doc.as_item_mut(), path).and_then(Item::as_array_mut)
}
