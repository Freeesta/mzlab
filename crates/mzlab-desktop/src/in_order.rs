//! A file read by plain positioned reads, for the thread that reads a whole file from its first byte to its last (the fingerprints). The system
//! reads ahead of such a stream in large runs, which it does not do for the page faults of a memory map on an external disk; the pages it brings are
//! the ones the decoder then finds in memory through its map. The bytes read are the same as through the map.

use std::fs::File;
use std::path::{Path, PathBuf};

use mzlab_core::idxread::{read_error, ReadAt};
use mzlab_core::readers::{FileSet, Member};
use mzlab_core::{Error, Result};

pub(crate) struct FileAt(File);

impl FileAt {
    pub(crate) fn open(path: &Path) -> std::io::Result<(FileAt, u64)> {
        let f = File::open(path)?;
        let size = f.metadata()?.len();
        Ok((FileAt(f), size))
    }
}

impl ReadAt for FileAt {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        #[cfg(unix)]
        let done = std::os::unix::fs::FileExt::read_exact_at(&self.0, buf, off).is_ok();
        #[cfg(windows)]
        let done = {
            use std::os::windows::fs::FileExt;
            let mut at = 0;
            while at < buf.len() {
                match self.0.seek_read(&mut buf[at..], off + at as u64) {
                    Ok(n) if n > 0 => at += n,
                    _ => break,
                }
            }
            at == buf.len()
        };
        if done {
            Ok(())
        } else {
            Err(read_error(off, buf.len()))
        }
    }
}

/// The members of a dataset, each read in order from its file (`natives::fileset` maps them instead).
pub(crate) fn fileset(members: &[(String, PathBuf)]) -> Result<FileSet> {
    let mut out = Vec::new();
    for (name, path) in members {
        let (f, dim) = FileAt::open(path)
            .map_err(|e| Error::new("err.file.raw").with("detail", e.to_string()))?;
        out.push(Member {
            name: name.clone(),
            dim,
            data: Box::new(f),
            sha1: None,
        });
    }
    Ok(FileSet { members: out })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mzlab_core::upload;

    /// The fingerprints of a dataset read in order are the ones of the same dataset mapped; a read past the end is an error, not a short answer.
    #[test]
    fn the_fingerprints_are_those_of_the_mapped_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.raw");
        let bytes: Vec<u8> = (0..3_500_000u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();
        std::fs::write(&path, &bytes).unwrap();
        let members = vec![("a.raw".to_string(), path.clone())];
        let in_order = upload::impronte(&mut fileset(&members).unwrap()).unwrap();
        let mapped = upload::impronte(&mut crate::natives::fileset(&members).unwrap()).unwrap();
        assert_eq!(in_order.len(), 1);
        for (a, b) in in_order.iter().zip(&mapped) {
            assert_eq!(
                (&a.sha256, &a.sha1, &a.probe, a.dim),
                (&b.sha256, &b.sha1, &b.probe, b.dim)
            );
        }
        let (mut f, size) = FileAt::open(&path).unwrap();
        let mut buf = [0u8; 16];
        f.read_at(size - 16, &mut buf).unwrap();
        assert_eq!(&buf[..], &bytes[bytes.len() - 16..]);
        assert!(f.read_at(size - 8, &mut buf).is_err());
    }
}
