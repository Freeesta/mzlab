//! `emit`: where the text of a command goes, the standard output or the file of `--out` (a failed write is `err.cli.out`, exit 6).

use std::path::{Path, PathBuf};

use mzlab_core::error::Error;

use crate::Outcome;

/// Writes `bytes` whole or not at all: a temporary file of the same folder, then a rename, so a failed write leaves the old file as it was. A
/// symlink is written through; a device or pipe (`/dev/stdout`) is written in place.
pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let target = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if target.exists() && !target.is_file() {
        return std::fs::write(&target, bytes);
    }
    let name = target
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let part = target.with_file_name(format!(".{name}.{}.part", crate::flow_out::lock::pid()));
    let done = std::fs::write(&part, bytes).and_then(|_| std::fs::rename(&part, &target));
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// The text to the standard output, or to the file of `--out`.
pub(crate) fn emit(t: impl Into<Vec<u8>>, out: &Option<PathBuf>) -> Outcome {
    let t: Vec<u8> = t.into();
    match out {
        None => Outcome::ok(t),
        Some(p) => write_whole(p, &t).map_or_else(
            |e| {
                Outcome::fail_error(
                    &Error::new("err.cli.out").with("path", format!("{}: {e}", p.display())),
                )
            },
            |_| Outcome::ok(Vec::new()),
        ),
    }
}
