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
    pair: Option<Pair>,
}

pub(crate) struct Snapshot(Vec<Input>);

impl Snapshot {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let entries = members(path)?;
        refuse_growing(&entries)?;
        let mut inputs = Vec::new();
        for (name, p) in entries {
            let pair = known_pair(&p);
            let f = File::open(&p).map_err(io)?;
            let dim = f.metadata().map_err(io)?.len();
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

    pub(crate) fn prints(&self) -> Result<Option<Vec<Fingerprint>>> {
        let Some(pairs) = self
            .0
            .iter()
            .map(|m| m.pair.clone())
            .collect::<Option<Vec<_>>>()
        else {
            return Ok(None);
        };
        let mut fs = self.files();
        let mut values = Vec::new();
        for (m, (sha256, sha1)) in fs.members.iter_mut().zip(pairs) {
            values.push((sha256, sha1.unwrap_or_default(), probe(&mut m.data, m.dim)?));
        }
        Ok(known_fingerprints(&mut fs, &values))
    }
}

#[test]
fn replacing_a_path_does_not_change_worker_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.raw");
    std::fs::write(&path, b"old").unwrap();
    let snap = Snapshot::open(&path).unwrap();
    std::fs::rename(&path, dir.path().join("old.raw")).unwrap();
    std::fs::write(&path, b"new").unwrap();
    let mut bytes = [0; 3];
    snap.files().members[0].data.read_at(0, &mut bytes).unwrap();
    assert_eq!(&bytes, b"old");
}
