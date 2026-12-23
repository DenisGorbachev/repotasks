pub fn sparse_index_path(name: &str) -> Option<String> {
    let name = name.to_ascii_lowercase();
    match name.len() {
        1 | 2 => Some(format!("{}/{name}", name.len())),
        3 => Some(format!("3/{}/{name}", name.get(..1)?)),
        _ => Some(format!("{}/{}/{name}", name.get(..2)?, name.get(2..4)?)),
    }
}
