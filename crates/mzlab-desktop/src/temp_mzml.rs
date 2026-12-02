//! A temporary mzML in the temp folder that is deleted when an error leaves its writer: `?` on a failed write would otherwise leave the
//! half-written `mzlab-<pid>-*.mzML` behind. `keep` hands the file over once it is complete.

use std::path::{Path, PathBuf};

pub(crate) struct TempMzml(Option<PathBuf>);

impl TempMzml {
    pub(crate) fn new(path: &Path) -> TempMzml {
        TempMzml(Some(path.to_path_buf()))
    }

    /// The file is complete and registered elsewhere: it stays.
    pub(crate) fn keep(mut self) {
        self.0 = None;
    }
}

impl Drop for TempMzml {
    fn drop(&mut self) {
        if let Some(p) = &self.0 {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TempMzml;

    #[test]
    fn the_file_is_removed_on_drop_and_kept_after_keep() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a.mzML"), d.path().join("b.mzML"));
        std::fs::write(&a, b"x").unwrap();
        std::fs::write(&b, b"x").unwrap();
        drop(TempMzml::new(&a));
        TempMzml::new(&b).keep();
        assert!(!a.exists());
        assert!(b.exists());
    }
}
