//! Indexes kept between runs, in the store `mzlab-cli --cache app` reads too (`idx_store`): when `lr_index` builds the index of an mzML, a copy goes to
//! `<index folder>-kept/` as an entry named by the SHA-256 of the file (the CLI's name), with its checksum and a note `<entry>.keep` (the `missing` of
//! the answer, the size and name of the file, so that the next run finds it without hashing). `lr_index` first looks there: an entry built from that very
//! file (size and probe, `Index::built_from`) by this version of the engine is copied back and nothing is built. An entry the CLI wrote is found by the
//! SHA-256 of the file. The folder has a size cap (least recently used first, whoever wrote the entry) and `lr_kept` empties it.
//! Samples of a maker's file are not kept: their index has no single source file to check against.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use mzlab_cli::idx_cache::store as idx_store;
use mzlab_core::Result;
use serde_json::{json, Value};

use crate::engine::State;
use crate::rpc::{map_file, text, Answer};

/// Most bytes the kept indexes may hold after a cold start: the least recently used go first.
pub const KEPT_CAP: u64 = 4 << 30;

/// The note of an entry, beside it: `<missing> <size> <name>`.
fn note_of(entry: &Path) -> PathBuf {
    entry.with_extension("keep")
}

fn read_note(entry: &Path) -> Option<(u64, u64, String)> {
    let t = std::fs::read_to_string(note_of(entry)).ok()?;
    let mut p = t.trim_end().splitn(3, ' ');
    Some((
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
        p.next()?.to_string(),
    ))
}

/// An entry with everything that goes with it: its checksum and its note.
fn drop_pair(entry: &Path) {
    for p in [
        entry.to_path_buf(),
        note_of(entry),
        idx_store::sum_of(entry),
    ] {
        let _ = std::fs::remove_file(p);
    }
}

/// Marks the entry as used now, for the cap.
fn touch(entry: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(entry) {
        let _ = f.set_modified(SystemTime::now());
    }
}

/// The entry of this engine whose note says it was built from a file of `size` bytes called `name`, and its `missing`.
fn find_by_note(dir: &Path, size: u64, name: &str) -> Option<(PathBuf, u64)> {
    let tail = idx_store::current_tail();
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let entry = e.path();
        let ok = entry.file_name()?.to_string_lossy().ends_with(&tail);
        let (missing, s, n) = read_note(&entry).filter(|_| ok)?;
        (s == size && n == name).then_some((entry, missing))
    })
}

/// `(index, bytes, last use)` of every index in the kept folder.
fn kept_list(dir: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "mzidx"))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((e.path(), m.len(), m.modified().ok()?))
        })
        .collect()
}

/// Removes the least recently used indexes of `dir` until at most `cap` bytes are left; answers the bytes left.
pub(crate) fn trim(dir: &Path, cap: u64) -> u64 {
    let mut all = kept_list(dir);
    all.sort_by_key(|x| std::cmp::Reverse(x.2));
    let mut held = 0u64;
    for (p, size, _) in all {
        if held + size > cap {
            drop_pair(&p);
        } else {
            held += size;
        }
    }
    held
}

impl State {
    fn kept_dir(&self) -> Result<PathBuf> {
        let dir = &self.indexer()?.dir;
        let mut name = dir.file_name().unwrap_or_default().to_os_string();
        name.push("-kept");
        Ok(dir.with_file_name(name))
    }

    /// `lr_index` through the kept indexes: a kept one when it belongs to this file, else the build, which then goes to the store.
    pub(crate) fn lr_index_kept(&self, name: &str) -> Result<Answer> {
        let plain = self
            .store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(name)
            .filter(|e| e.nat.is_none())
            .map(|e| e.path.clone());
        let index = self.indexer()?.path(name)?;
        if let Some(a) = plain.as_ref().and_then(|s| self.kept_take(name, s, &index)) {
            return Ok(a);
        }
        let out = self.lr_index(name)?;
        if let (Some(source), Answer::Text(t)) = (&plain, &out) {
            let missing = serde_json::from_str::<Value>(t)
                .ok()
                .and_then(|j| j["missing"].as_u64());
            if let Some(m) = missing {
                let _ = self.kept_put(source, &index, m);
            }
        }
        Ok(out)
    }

    /// A copy of the index built from `source` goes to the store under the CLI's name, with its note; the cap then trims the store.
    fn kept_put(&self, source: &Path, index: &Path, missing: u64) -> Result<()> {
        let dir = self.kept_dir()?;
        let io = |e: std::io::Error| mzlab_core::Error::new("err.file.index").with("detail", e);
        let sha = idx_store::sha256(source)
            .ok_or_else(|| mzlab_core::Error::new("err.file.index").with("detail", "hash"))?;
        let entry = dir.join(idx_store::entry_name(&sha, ""));
        idx_store::put(
            &dir,
            index,
            entry
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default(),
        )
        .map_err(io)?;
        let size = std::fs::metadata(source).map_err(io)?.len();
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        std::fs::write(note_of(&entry), format!("{missing} {size} {name}")).map_err(io)?;
        trim(&dir, KEPT_CAP);
        Ok(())
    }

    /// The kept index of `source` copied to `index` when it was built from the file as it is now. The note finds it without hashing; an entry without a
    /// note (the CLI's) is found by the SHA-256 of the file, and its checksum is verified too. A kept index of other bytes is left to the cap.
    fn kept_take(&self, name: &str, source: &Path, index: &Path) -> Option<Answer> {
        let t0 = std::time::Instant::now();
        let dir = self.kept_dir().ok()?;
        let size = std::fs::metadata(source).ok()?.len();
        let fname = source.file_name()?.to_string_lossy().into_owned();
        let (entry, missing, foreign) = match find_by_note(&dir, size, &fname) {
            Some((e, m)) => (e, m, false),
            None => {
                let e = dir.join(idx_store::entry_name(&idx_store::sha256(source)?, ""));
                let m = read_note(&e).map(|n| n.0);
                (e.clone(), m.unwrap_or(0), m.is_none())
            }
        };
        if !entry.exists() || (foreign && !idx_store::is_sound(&entry)) {
            return None;
        }
        let same = || -> Option<bool> {
            let mut f = std::fs::File::open(source).ok()?;
            let (r, n) = map_file(&entry).ok()?;
            let ix = mzlab_core::idxread::Index::open_lean(r, n).ok()?;
            ix.built_from(&mut f, size).ok()
        };
        if same() != Some(true) {
            return None;
        }
        self.drop_lr_index(name);
        let _ = std::fs::remove_file(index);
        // a copy, never a link: what the page writes to its index must not reach the store (the CLI copies too)
        std::fs::copy(&entry, index).ok()?;
        touch(&entry);
        // `kept`: the evidence that nothing was built (the page logs it)
        Some(Answer::Text(
            json!({ "ms": t0.elapsed().as_millis() as u64, "missing": missing, "cause": "", "kept": true }).to_string(),
        ))
    }

    /// A cold start (`lr_clear` with `keep`): the store already holds the indexes (they were put when built); the cap trims it and the notes without
    /// an entry go. Answers how many of the session's indexes are in the store: `lr_clear` removes the session's own.
    pub(crate) fn keep_indexes(&self) -> usize {
        let (Ok(b), Ok(dir)) = (self.indexer(), self.kept_dir()) else {
            return 0;
        };
        trim(&dir, KEPT_CAP);
        // a note without its entry (the entry was removed by the cap or by hand) is of no use
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for p in rd.flatten().map(|e| e.path()) {
                if p.extension().is_some_and(|x| x == "keep") && !p.with_extension("mzidx").exists()
                {
                    let _ = std::fs::remove_file(p);
                }
            }
        }
        let tail = idx_store::current_tail();
        let noted: Vec<String> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().ends_with(&tail))
            .filter_map(|p| read_note(&p).map(|n| n.2))
            .collect();
        crate::rpc::index_list(&b)
            .iter()
            .filter(|(n, _)| noted.contains(n))
            .count()
    }

    /// The indexes at `lr_clear`: a cold start (`keep`) moves what it can to the kept folder, a full reset empties that folder too, the reset
    /// «Files» leaves it; every index still beside the session's then goes. Answers the text of `lr_clear`: `{"kept": n}` when indexes were kept.
    pub(crate) fn clear_indexes(&self, p: &Value) -> Result<String> {
        let mut out = String::from("{}");
        if p["keep"].as_bool().unwrap_or(false) {
            let n = self.keep_indexes();
            if n > 0 {
                out = json!({ "kept": n }).to_string();
            }
        } else if p["scope"].is_null() {
            self.lr_kept(&json!({ "clear": true }))?;
        }
        let b = self.indexer()?;
        for (name, _) in crate::rpc::index_list(&b) {
            b.remove(&name);
        }
        Ok(out)
    }

    /// `lr_kept {clear?}`: `{bytes, n, cap}` of the kept indexes, after emptying the folder when `clear` is true.
    pub(crate) fn lr_kept(&self, p: &Value) -> Result<Answer> {
        let dir = self.kept_dir()?;
        if p["clear"].as_bool().unwrap_or(false) {
            let _ = std::fs::remove_dir_all(&dir);
        }
        let all = kept_list(&dir);
        text(json!({ "bytes": all.iter().map(|x| x.1).sum::<u64>(), "n": all.len(), "cap": KEPT_CAP }).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cap_removes_the_least_recently_used() {
        let dir = tempfile::tempdir().unwrap();
        let at = |s: u64| SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(s);
        for (name, age) in [("old", 100), ("mid", 200), ("new", 300)] {
            let p = dir.path().join(format!("{name}.mzidx"));
            std::fs::write(&p, [0u8; 10]).unwrap();
            std::fs::write(note_of(&p), "x").unwrap();
            let f = std::fs::File::options().write(true).open(&p).unwrap();
            f.set_modified(at(age)).unwrap();
        }
        assert_eq!(trim(dir.path(), 25), 20);
        let mut left: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        left.sort();
        assert_eq!(left, ["mid.keep", "mid.mzidx", "new.keep", "new.mzidx"]);
        assert_eq!(trim(dir.path(), 5), 0);
    }
}
