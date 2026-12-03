//! Start-up shortcut for `recover`: hashing every file of `web/` delays the first paint on a slow disk, so after a full check passes a stamp
//! (names, sizes and modification times, plus the native version) is stored next to the folder; while the stamp still matches only `stat` runs.

use super::*;

const STAMP: &str = "web.stamp";

/// Fingerprint of the folder from metadata only (no file is read); `None` when it cannot be listed.
fn fingerprint(web: &Path, native: &str) -> Option<String> {
    let mut names = Vec::new();
    walk(web, web, &mut names).ok()?;
    names.sort();
    let mut buf = native.to_string();
    for n in names {
        let m = fs::symlink_metadata(web.join(&n)).ok()?;
        let t = m
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?;
        buf.push_str(&format!("\n{n}\t{}\t{}", m.len(), t.as_nanos()));
    }
    Some(sha256_hex(buf.as_bytes()))
}

/// True when the folder is the one a full check accepted (same files, sizes and times, same native version).
pub(super) fn unchanged(data: &Path, web: &Path, native: &str) -> bool {
    match (
        fs::read_to_string(data.join(STAMP)),
        fingerprint(web, native),
    ) {
        (Ok(s), Some(f)) => s == f,
        _ => false,
    }
}

/// Stores the stamp after a full check passed.
pub(super) fn store(data: &Path, web: &Path, native: &str) {
    if let Some(f) = fingerprint(web, native) {
        let _ = fs::write(data.join(STAMP), f);
    }
}

/// Drops the stamp (the folder was set aside or replaced).
pub(super) fn clear(data: &Path) {
    let _ = fs::remove_file(data.join(STAMP));
}
