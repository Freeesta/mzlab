//! All decoders and the fingerprint pass read the same open files even if a path is replaced.
use super::*;
use mzlab_core::idxread::ReadAt;
use std::sync::Arc;

struct Shared(Arc<Mutex<File>>);

impl ReadAt for Shared {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        let mut file = self
            .0
            .lock()
            .map_err(|_| mzlab_core::Error::work_stopped("file lock"))?;
        ReadAt::read_at(&mut *file, off, buf)
    }
}

struct Input {
    name: String,
    dim: u64,
    data: Arc<Mutex<File>>,
    pair: Option<(SystemTime, Pair)>,
}

impl Input {
    fn checked_metadata(&self) -> Result<std::fs::Metadata> {
        let file = self
            .data
            .lock()
            .map_err(|_| mzlab_core::Error::work_stopped("file lock"))?;
        let meta = file.metadata().map_err(io)?;
        if meta.len() != self.dim {
            return Err(mzlab_core::Error::work_stopped("input file size changed"));
        }
        Ok(meta)
    }
}

pub(crate) struct Snapshot(Vec<Input>);

impl Snapshot {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let entries = members(path)?;
        refuse_growing(&entries)?;
        let mut inputs = Vec::new();
        for (name, p) in entries {
            let f = File::open(&p).map_err(io)?;
            let meta = f.metadata().map_err(io)?;
            let dim = meta.len();
            // The opened object, not a second lookup of its possibly replaced path.
            let pair = meta.modified().ok().and_then(|time| {
                let seen = BOTH.lock().ok()?;
                seen.iter()
                    .find(|e| e.path == p && e.len == dim && e.time == Some(time))
                    .map(|e| (time, e.sha.clone()))
            });
            inputs.push(Input {
                name,
                dim,
                data: Arc::new(Mutex::new(f)),
                pair,
            });
        }
        Ok(Self(inputs))
    }

    pub(crate) fn files(&self) -> FileSet {
        FileSet {
            members: self
                .0
                .iter()
                .map(|m| Member {
                    name: m.name.clone(),
                    dim: m.dim,
                    data: Box::new(Shared(m.data.clone())),
                    sha1: None,
                })
                .collect(),
        }
    }

    /// Hashing reads exactly the recorded lengths. Check the same handles even on a cache miss.
    pub(crate) fn check_lengths(&self) -> Result<()> {
        for input in &self.0 {
            input.checked_metadata()?;
        }
        Ok(())
    }

    pub(crate) fn prints(&self) -> Result<Option<Vec<Fingerprint>>> {
        let mut fs = self.files();
        let mut values = Vec::new();
        for (input, m) in self.0.iter().zip(&mut fs.members) {
            let Some((time, (sha256, sha1))) = &input.pair else {
                return Ok(None);
            };
            if input.checked_metadata()?.modified().ok() != Some(*time) {
                return Ok(None);
            }
            let sample = probe(&mut m.data, m.dim)?;
            if input.checked_metadata()?.modified().ok() != Some(*time) {
                return Ok(None);
            }
            values.push((sha256.clone(), sha1.clone().unwrap_or_default(), sample));
        }
        Ok(known_fingerprints(&mut fs, &values))
    }
}

#[test]
fn replacing_a_path_does_not_change_worker_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.raw");
    std::fs::write(&path, b"old").unwrap();
    hash_file(&path, true).unwrap();
    let snap = Snapshot::open(&path).unwrap();
    std::fs::rename(&path, dir.path().join("old.raw")).unwrap();
    std::fs::write(&path, b"replacement").unwrap();
    let mut bytes = [0; 3];
    snap.files().members[0].data.read_at(0, &mut bytes).unwrap();
    assert_eq!(&bytes, b"old");
    assert!(snap.prints().unwrap().is_some());
}

#[test]
fn in_place_write_invalidates_the_cached_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.raw");
    std::fs::write(&path, b"old").unwrap();
    hash_file(&path, true).unwrap();
    let snap = Snapshot::open(&path).unwrap();
    assert!(snap.prints().unwrap().is_some());
    std::fs::write(&path, b"new").unwrap();
    // Force a distinct stamp even on filesystems with coarse timestamp resolution.
    let f = File::options().write(true).open(&path).unwrap();
    f.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000))
        .unwrap();
    drop(f);
    assert!(snap.prints().unwrap().is_none());
}
