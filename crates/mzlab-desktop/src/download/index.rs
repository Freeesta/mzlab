//! The slim packages of `download.rs`: the download has no Flash index (`index: "rebuild"` in the catalog); the app adds it with `mzlab_lib::build::complete_index`
//! and the file must then be the one the catalog names in `full` (the rebuild is deterministic, so this also catches a wrong rebuild).

use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{DlError, Package, Progress};
use crate::libraries::{Folder, META};

/// The file a slim package becomes once its index is added: what the sidecar and the state of the folder go by.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Full {
    pub size: u64,
    pub sha256: String,
}

/// A catalog entry is either complete (no `index`) or `rebuild` with the size and SHA-256 of the complete file.
pub(super) fn valid(p: &Package) -> bool {
    match (&p.index, &p.full) {
        (None, _) => true,
        (Some(i), Some(f)) => {
            i == "rebuild"
                && f.size > 0
                && f.sha256.len() == 64
                && f.sha256.bytes().all(|b| b.is_ascii_hexdigit())
        }
        _ => false,
    }
}

/// Completes the verified file `path` of a slim package and checks it against `full`; returns the SHA-256 the sidecar records (the installed file's).
pub(super) fn add(
    folder: &Folder,
    pkg: &Package,
    path: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> Result<String, DlError> {
    let Some(full) = pkg.full.as_ref().filter(|_| pkg.index.is_some()) else {
        return Ok(pkg.sha256.clone());
    };
    let n = pkg.pieces.len();
    progress(Progress {
        id: pkg.id.clone(),
        piece: n,
        pieces: n,
        bytes: pkg.size,
        total: pkg.size,
        phase: Some("index"),
    });
    let res = complete_file(folder, path, &pkg.id).and_then(|_| {
        let ok = fs::metadata(path).is_ok_and(|m| m.len() == full.size)
            && fs::File::open(path).is_ok_and(|mut f| sha256_of(&mut f) == full.sha256);
        if ok {
            Ok(())
        } else {
            Err(DlError::new("lib.dl.err.hash", format!("{} index", pkg.id)))
        }
    });
    // Cancel may have been pressed while the index was built: the staged file goes, the verified pieces stay for a retry
    let res = res.and_then(|_| super::check_cancel(cancel));
    if res.is_err() {
        let _ = fs::remove_file(path);
    }
    res.map(|_| full.sha256.clone())
}

/// Adds the Flash index to the slim file `path` in place (the scratch space is a file of the folder's `.mzlab/`, removed afterwards).
fn complete_file(folder: &Folder, path: &Path, id: &str) -> Result<(), DlError> {
    use mzlab_lib::io::FileIo;
    use mzlab_lib::read::{Library, CACHE_BYTES};
    let open = |p: &Path, create: bool| {
        fs::File::options()
            .read(true)
            .write(true)
            .create(create)
            .truncate(create)
            .open(p)
            .map(FileIo::new)
            .map_err(DlError::io)
    };
    let main = open(path, false)?;
    let scratch_rel = format!("{META}/{id}.scratch");
    let scratch_path = folder
        .resolve(&scratch_rel)
        .map_err(|e| DlError::io(e.key))?;
    let scratch = open(&scratch_path, true)?;
    let res = Library::open(main.clone(), CACHE_BYTES / 4)
        .and_then(|lib| mzlab_lib::build::complete_index(&lib, &mut main.clone(), scratch))
        .map(|_| ());
    let _ = fs::remove_file(&scratch_path);
    res.map_err(|e| DlError::new("lib.dl.err.io", e.to_string()))
}

fn sha256_of(f: &mut fs::File) -> String {
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    h.finalize().iter().map(|x| format!("{x:02x}")).collect()
}
