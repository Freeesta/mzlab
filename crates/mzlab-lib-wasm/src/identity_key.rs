//! Structural alternative for callers reading only the library-local alt field.
pub(super) fn key(ik: &str, name: &str) -> (String, String) {
    let block = ik.chars().take(14).collect::<String>().to_uppercase();
    let mut words = name.split_whitespace().collect::<Vec<_>>();
    if words.len() > 1 {
        let last = words.last().copied().unwrap_or_default();
        let tag = last.strip_prefix('[').unwrap_or(last).as_bytes();
        if matches!(tag, [b'M' | b'm', b'+' | b'-', ..]) {
            words.pop();
        }
    }
    let mut n = words.concat().to_lowercase();
    n.retain(char::is_alphanumeric);
    if n.starts_with("unknown") || matches!(n.as_str(), "na" | "null") {
        n.clear();
    }
    (block, n)
}

pub(super) fn same(a: &(String, String), b: &(String, String)) -> bool {
    if !a.0.is_empty() && !b.0.is_empty() {
        return a.0 == b.0;
    }
    !a.1.is_empty() && a.1 == b.1
}

#[test]
fn the_next_distinct_hit_survives_compaction() {
    assert!(!same(&key("AAA", "Acid"), &key("BBB", "Acid")));
    assert!(!same(&key("AAA", "α-acid"), &key("BBB", "β-acid")));
    assert!(same(&key("", "Α-acid"), &key("", "α acid [M+H]+")));
    let first = key("AAAAAAAAAAAAAA-B", "A-cid [M+H]+");
    let hits = [key("", "Acid M-Na"), key("", "B")];
    assert_eq!(hits.iter().position(|x| !same(&first, x)), Some(1));
    assert!(!same(&key("", "unknown"), &key("", "Unknown")));
}
