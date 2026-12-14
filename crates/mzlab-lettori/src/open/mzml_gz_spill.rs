//! Native inflate of a gzip member to a temp file read by offset (app and CLI), so memory stays flat and the inflated size is bounded by free disk only.
//! The file is removed when its `ReadAt` is dropped, on error too; a cut stream keeps what it inflated. The site streams to OPFS instead (`gz-flusso.js`).

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use mzlab_core::error::{Error, Result};
use mzlab_core::gunzip::Members;
use mzlab_core::idxread::ReadAt;
use mzlab_core::readers::Member;

static SERIAL: AtomicU64 = AtomicU64::new(0);

/// The inflated bytes on disk; the file goes away with the value.
struct Spill {
    file: File,
    path: PathBuf,
}

impl ReadAt for Spill {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        self.file.read_at(off, buf)
    }
}

impl Drop for Spill {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Beside the index cache when `MZLAB_CACHE` names an existing folder, else the system temp folder.
fn spill_dir() -> PathBuf {
    match std::env::var_os("MZLAB_CACHE").map(PathBuf::from) {
        Some(d) if d.is_dir() => d,
        _ => std::env::temp_dir(),
    }
}

fn disk_full(detail: impl std::fmt::Display) -> Error {
    Error::new("err.file.diskFull").with("detail", detail)
}

/// Free bytes of the volume holding `dir` (unix; elsewhere unknown, and the write error is the orderly stop).
#[cfg(unix)]
fn free_bytes(dir: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c` is a NUL-terminated path and `s` a writable statvfs.
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    Some((s.f_bavail as u64).saturating_mul(s.f_frsize as u64))
}

#[cfg(not(unix))]
fn free_bytes(_: &Path) -> Option<u64> {
    None
}

/// The ISIZE of the last member (inflated size modulo 2^32): a lower bound of what the stream inflates to.
fn isize_hint(m: &mut Member) -> u64 {
    let mut b = [0u8; 4];
    if m.dim >= 18 && m.data.read_at(m.dim - 4, &mut b).is_ok() {
        u32::from_le_bytes(b) as u64
    } else {
        0
    }
}

/// `m` inflated into a file of `dir`, as a `ReadAt` and its size.
pub(super) fn inflate_in(mut m: Member, dir: &Path) -> Result<(Box<dyn ReadAt>, u64)> {
    let need = isize_hint(&mut m).max(m.dim);
    if let Some(free) = free_bytes(dir).filter(|f| need > *f) {
        return Err(disk_full(format!(
            "{} MB needed, {} MB free",
            need >> 20,
            free >> 20
        )));
    }
    let path = dir.join(format!(
        "mzlab-gz-{}-{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(disk_full)?;
    // from here the guard removes the file on every exit
    let mut spill = Spill { file, path };
    let mut src = Members::new(std::io::BufReader::with_capacity(
        1 << 16,
        super::mzml_gz::Stream::new(m),
    ));
    let mut block = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        match src.read(&mut block) {
            Ok(0) => break,
            Ok(n) => {
                spill.file.write_all(&block[..n]).map_err(disk_full)?;
                total += n as u64;
            }
            // a cut stream (download stopped) keeps what it inflated; the spectra it lacks are counted by `mancanti`
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof && total > 0 => break,
            Err(e) => return Err(Error::new("err.file.zlib").with("detail", e)),
        }
    }
    // nothing inflated (an empty file, the magic bytes or the header alone): the page's inflate refuses it so (`rust-carica.js` `inflate`)
    if total == 0 {
        return Err(Error::new("err.file.zlib").with("detail", "truncated"));
    }
    Ok((Box::new(spill), total))
}

/// `src` (already decoded: a transcoded mzML) into a temp file of the spill folder; `need` is a lower bound of its size, for the disk check.
pub(super) fn from_reader(src: &mut dyn Read, need: u64) -> Result<(Box<dyn ReadAt>, u64)> {
    let dir = spill_dir();
    if let Some(free) = free_bytes(&dir).filter(|f| need.saturating_mul(2) > *f) {
        return Err(disk_full(format!("{} MB needed, {} MB free", need >> 20, free >> 20)));
    }
    let path = dir.join(format!("mzlab-enc-{}-{}.tmp", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    let file = OpenOptions::new().read(true).write(true).create_new(true).open(&path).map_err(disk_full)?;
    let mut spill = Spill { file, path };
    let mut block = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = src.read(&mut block).map_err(|e| Error::new("err.file.xml").with("detail", e))?;
        if n == 0 {
            break;
        }
        spill.file.write_all(&block[..n]).map_err(disk_full)?;
        total += n as u64;
    }
    Ok((Box::new(spill), total))
}

pub(super) fn inflate(m: Member) -> Result<(Box<dyn ReadAt>, u64)> {
    inflate_in(m, &spill_dir())
}

#[cfg(test)]
#[path = "mzml_gz_spill_tests.rs"]
mod tests;
