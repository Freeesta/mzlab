//! Test helper: a `.mzfeat` table with the version of the crate taken out of its meta, so that the committed golden tables do not change when the
//! version is raised. Only the bytes the version decides change: `"crate":"X.Y.Z"`, `crate=X.Y.Z ` in the recipe text and the `recipe_hash`
//! computed from that text. The container is rebuilt around the new meta (length, padding to 64 bytes); the arrays are copied as they are.
//! The writers still write the real version; only the tests compare and store this form.

const FIXED: &str = "0.0.0";

/// `table` with the crate version replaced by `0.0.0` and the recipe hash zeroed (see the module header).
pub fn version_free(table: &[u8]) -> Vec<u8> {
    assert!(
        table.len() >= 16 && &table[..8] == b"MZFEAT01",
        "not a .mzfeat table"
    );
    let len = u64::from_le_bytes(table[8..16].try_into().unwrap()) as usize;
    let end = 16 + len;
    let arrays = end.div_ceil(64) * 64;
    let meta = std::str::from_utf8(&table[16..end]).expect("meta is JSON text");
    let v = env!("CARGO_PKG_VERSION");
    let mut meta = meta
        .replace(
            &format!("\"crate\":\"{v}\""),
            &format!("\"crate\":\"{FIXED}\""),
        )
        .replace(&format!("crate={v} "), &format!("crate={FIXED} "));
    let key = "\"recipe_hash\":\"";
    if let Some(i) = meta.find(key) {
        let from = i + key.len();
        let n = meta[from..].find('"').unwrap();
        meta.replace_range(from..from + n, &"0".repeat(n));
    }
    let mut out = Vec::with_capacity(table.len());
    out.extend_from_slice(&table[..8]);
    out.extend_from_slice(&(meta.len() as u64).to_le_bytes());
    out.extend_from_slice(meta.as_bytes());
    out.resize((16 + meta.len()).div_ceil(64) * 64, 0);
    out.extend_from_slice(&table[arrays..]);
    out
}

#[test]
fn the_version_and_its_hash_are_the_only_changes() {
    let v = env!("CARGO_PKG_VERSION");
    let meta = format!(
        "{{\"crate\":\"{v}\",\"recipe\":\"crate={v} feat=3\",\"recipe_hash\":\"{}\"}}",
        "a".repeat(32)
    );
    let mut t = b"MZFEAT01".to_vec();
    t.extend_from_slice(&(meta.len() as u64).to_le_bytes());
    t.extend_from_slice(meta.as_bytes());
    t.resize(t.len().div_ceil(64) * 64, 0);
    t.extend_from_slice(&[7, 8, 9]);
    let f = version_free(&t);
    let text = String::from_utf8_lossy(&f[16..]);
    assert!(
        text.contains("\"crate\":\"0.0.0\"")
            && text.contains("crate=0.0.0 feat=3")
            && !text.contains(v)
            || v == "0.0.0"
    );
    assert!(f.ends_with(&[7, 8, 9]) && f.len() % 64 == 3);
    assert_eq!(version_free(&f), f, "idempotent");
}
