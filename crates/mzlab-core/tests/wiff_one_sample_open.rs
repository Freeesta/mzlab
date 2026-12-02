//! A route that wants one sample of a `.wiff` pair (`open_only_id`) reads only the blocks of that injection in the `.wiff.scan`, and what it gives is what the
//! whole pair gives for it. Synthetic pair of `tools/wiff_isolation.py`, skipped without python3.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use mzlab_core::error::Result;
use mzlab_core::idxread::ReadAt;
use mzlab_core::readers::{FileSet, Limits, Member};
use mzlab_core::wiff::reader::{open_only, open_only_id};

type Log = Rc<RefCell<Vec<(u64, u64)>>>;

/// A file in memory that logs the byte ranges read from it.
struct Counting(Vec<u8>, Log);

impl ReadAt for Counting {
    fn read_at(&mut self, off: u64, buf: &mut [u8]) -> Result<()> {
        buf.copy_from_slice(&self.0[off as usize..off as usize + buf.len()]);
        self.1.borrow_mut().push((off, off + buf.len() as u64));
        Ok(())
    }
}

fn set(dir: &Path, name: &str) -> (FileSet, Log) {
    let log: Log = Rc::default();
    let mut members = vec![];
    for (k, file) in [format!("{name}.wiff"), format!("{name}.wiff.scan")]
        .into_iter()
        .enumerate()
    {
        let bytes = std::fs::read(dir.join(&file)).unwrap();
        let data: Box<dyn ReadAt> = if k == 1 {
            Box::new(Counting(bytes.clone(), log.clone()))
        } else {
            Box::new(bytes.clone())
        };
        members.push(Member {
            name: file,
            dim: bytes.len() as u64,
            data,
            sha1: Some("0".repeat(40)),
        });
    }
    (FileSet { members }, log)
}

/// The bytes of the `.wiff.scan` covered by the ranges, as a sorted set of disjoint intervals.
fn covered(log: &Log) -> Vec<(u64, u64)> {
    // a BTreeMap keeps the ranges ordered by start without a sort call (the lint forbids them)
    let mut by_start = std::collections::BTreeMap::<u64, u64>::new();
    for &(a, b) in log.borrow().iter() {
        let e = by_start.entry(a).or_insert(b);
        *e = (*e).max(b);
    }
    let v = by_start;
    let mut out: Vec<(u64, u64)> = vec![];
    for (a, b) in v {
        match out.last_mut() {
            Some(l) if a <= l.1 => l.1 = l.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn total(v: &[(u64, u64)]) -> u64 {
    v.iter().map(|(a, b)| b - a).sum()
}

fn overlap(x: &[(u64, u64)], y: &[(u64, u64)]) -> u64 {
    let mut n = 0;
    for &(a, b) in x {
        for &(c, d) in y {
            n += b.min(d).saturating_sub(a.max(c));
        }
    }
    n
}

#[test]
fn a_one_sample_open_reads_only_the_blocks_of_that_sample() {
    let out = std::env::temp_dir().join(format!("mzlab_wiff_one_{}", std::process::id()));
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ok = Command::new("python3")
        .arg(root.join("tools/wiff_isolation.py"))
        .arg(&out)
        .output()
        .ok()
        .filter(|o| o.status.success());
    if ok.is_none() {
        assert!(
            std::env::var("MZLAB_GOLDEN_STRICT").is_err(),
            "python3 not available"
        );
        eprintln!("SKIP wiff_one_sample_open: python3 not available");
        return;
    }
    let limits = Limits::sito();
    let (fs, whole_log) = set(&out, "sano");
    let mut whole = open_only(fs, &limits, None).unwrap();
    let ids: Vec<u32> = whole.samples().iter().map(|s| s.id).collect();
    assert!(ids.len() > 2, "the fixture must hold several samples");
    let whole_read = covered(&whole_log);
    let mut seen = vec![];
    for (c, &id) in ids.iter().enumerate() {
        let (fs, log) = set(&out, "sano");
        let mut alone = open_only_id(fs, &limits, Some(id)).unwrap();
        let listed: Vec<_> = alone.samples().iter().map(|s| s.id).collect();
        assert_eq!(listed, ids, "the other samples still list");
        let a = alone.index(c).unwrap().len();
        assert_eq!(a, whole.index(c).unwrap().len(), "sample {c}");
        let read = covered(&log);
        assert!(
            total(&read) < total(&whole_read),
            "sample {c}: {} bytes read, the whole pair read {}",
            total(&read),
            total(&whole_read)
        );
        seen.push(read);
    }
    // what two samples read in common is the header at the front, never a block of either
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            assert!(
                overlap(&seen[i], &seen[j]) <= 4096,
                "samples {i} and {j} read {} bytes in common",
                overlap(&seen[i], &seen[j])
            );
        }
    }
}
