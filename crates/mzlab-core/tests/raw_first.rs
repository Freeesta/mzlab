//! RAW-FIRST-ONE-READ: the first window on a Thermo `.raw` from one reading of its head (`rawreader::first`) is what the reader behind the index
//! gives, byte for byte: the TIC of `early_tic`, and the scan at the apex, at a time or by number as `early_scan::bytes` of the reader. Checked on
//! the synthetic TSQ `.raw` of the readers tests in every run, on every `.raw` of the data repository (`MZLAB_DATI`, skipped when missing) and on
//! the files named in `MZLAB_RAW_FIRST` (paths separated by `:`, the large files of the reference library).
use std::path::{Path, PathBuf};

use mzlab_core::early_scan;
use mzlab_core::rawreader::{early_tic, first, Warm, Which};
use mzlab_core::readers::{self, tic_ms1, FileSet, Limits, Member, Reader};

#[path = "../../../tools/dati_percorsi.rs"]
mod dati_percorsi;
#[path = "../../mzlab-lettori/tests/common/thermo.rs"]
mod thermo;

fn file_set(p: &Path) -> FileSet {
    FileSet {
        members: vec![Member {
            name: p.file_name().unwrap().to_string_lossy().into_owned(),
            dim: std::fs::metadata(p).unwrap().len(),
            data: Box::new(std::fs::File::open(p).unwrap()),
            sha1: None,
        }],
    }
}

fn raws() -> Vec<PathBuf> {
    let mut out = std::collections::BTreeSet::new();
    if let Some(root) = dati_percorsi::radice() {
        for dir in ["dati/formati/thermo/raw", "dati/HRMS"] {
            let mut stack = vec![root.join(dir)];
            while let Some(d) = stack.pop() {
                for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                    } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("raw")) {
                        out.insert(p);
                    }
                }
            }
        }
    }
    let extra = std::env::var("MZLAB_RAW_FIRST").unwrap_or_default();
    out.extend(
        extra
            .split(':')
            .filter(|s| !s.is_empty())
            .map(PathBuf::from),
    );
    out.into_iter().collect()
}

/// Checks one file; `true` when the fast path gave its scans (a file whose head cannot say them goes the reader's way, also checked).
fn check(name: &str, fs: &dyn Fn() -> FileSet) -> bool {
    let Ok(mut l) = readers::open(fs(), &Limits::sito()) else {
        assert!(
            first(&mut fs(), Which::Apex, &mut |_, _| {}).is_none_or(|f| f.scan.is_none()),
            "{name}: a scan of a file the reader refuses"
        );
        return false;
    };
    let index = l.index(0).unwrap().to_vec();
    let Some(got) = first(&mut fs(), Which::Apex, &mut |_, _| {}) else {
        assert!(
            early_tic(&mut fs()).is_none(),
            "{name}: an early TIC but no first window"
        );
        return false;
    };
    let want_tic = tic_ms1(&index);
    assert_eq!(
        (&got.rt, &got.tic),
        (&want_tic.0, &want_tic.1),
        "{name}: TIC"
    );
    let Some(apex) = got.scan else { return false };
    // the apex as the page asks it: the first highest point of the TIC, then the scan nearest to its time
    let mut b = 0;
    (1..want_tic.1.len()).for_each(|i| {
        if want_tic.1[i] > want_tic.1[b] {
            b = i
        }
    });
    let k = early_scan::nearest(&index, want_tic.0[b]).unwrap();
    assert_eq!(
        apex,
        early_scan::bytes(&mut *l, 0, k).unwrap(),
        "{name}: apex scan {k}"
    );
    let n = index.len();
    let picks: Vec<usize> = (0..n).step_by((n / 25).max(1)).chain([n - 1]).collect();
    for &k in &picks {
        // a scan this path cannot read as the reader does (damaged: the reader gives its row with no points) is left to the reader
        if let Some(s) = first(&mut fs(), Which::K(k), &mut |_, _| {}).unwrap().scan {
            assert_eq!(
                s,
                early_scan::bytes(&mut *l, 0, k).unwrap(),
                "{name}: scan {k}"
            );
        }
        let t = index[k].rt + 0.001;
        let want = early_scan::nearest(&index, t).unwrap();
        if let Some(s) = first(&mut fs(), Which::Rt(t), &mut |_, _| {}).unwrap().scan {
            assert_eq!(
                s,
                early_scan::bytes(&mut *l, 0, want).unwrap(),
                "{name}: time {t}"
            );
        }
    }
    warm(name, fs, &want_tic, &index, &picks);
    // past the index: no scan, the TIC still
    assert!(
        first(&mut fs(), Which::K(n), &mut |_, _| {})
            .unwrap()
            .scan
            .is_none(),
        "{name}: a scan past the index"
    );
    true
}

/// One reader kept warm answers each scan of `picks` as a fresh first window, asked in any order (the clicks of the site, RAW-FIRST-CLICK-WARM),
/// and tells the same TIC.
fn warm(
    name: &str,
    fs: &dyn Fn() -> FileSet,
    want_tic: &(Vec<f64>, Vec<f64>),
    index: &[readers::ScanEntry],
    picks: &[usize],
) {
    let n = index.len();
    let mut heard = (Vec::new(), Vec::new());
    let mut warm = Warm::open(fs(), &mut |rt, tic| heard = (rt.to_vec(), tic.to_vec()))
        .expect("a warm reader where the first window gave a scan");
    assert_eq!(
        (&heard.0, &heard.1),
        (&want_tic.0, &want_tic.1),
        "{name}: warm TIC"
    );
    let mut asks: Vec<Which> = picks.iter().map(|&k| Which::K(k)).collect();
    asks.extend(picks.iter().rev().map(|&k| Which::Rt(index[k].rt + 0.001)));
    asks.extend([Which::Apex, Which::K(n), Which::K(0)]);
    for w in asks {
        assert_eq!(
            warm.scan(w),
            first(&mut fs(), w, &mut |_, _| {}).unwrap().scan,
            "{name}: warm"
        );
    }
}

#[test]
fn the_first_window_of_the_synthetic_raw_is_the_reader_s() {
    for version in [57, 63] {
        for layout in [thermo::Layout::DataFirst, thermo::Layout::DataLast] {
            for past in [None, Some(5)] {
                let mut r = thermo::Raw::tsq(version, 40);
                r.layout = layout;
                r.entry_past_the_end = past;
                let bytes = r.bytes();
                let fs = || FileSet {
                    members: vec![Member {
                        name: "x.raw".into(),
                        dim: bytes.len() as u64,
                        data: Box::new(bytes.clone()),
                        sha1: None,
                    }],
                };
                assert!(check(
                    &format!(
                        "v{version} data first {} past {past:?}",
                        layout == thermo::Layout::DataFirst
                    ),
                    &fs
                ));
            }
        }
    }
    let mut not_raw = FileSet {
        members: vec![Member {
            name: "x.raw".into(),
            dim: 4,
            data: Box::new(vec![0u8; 4]),
            sha1: None,
        }],
    };
    assert!(first(&mut not_raw, Which::Apex, &mut |_, _| {}).is_none());
    assert!(Warm::open(not_raw, &mut |_, _| {}).is_none());
}

#[test]
fn the_first_window_of_every_raw_is_the_reader_s() {
    let files = raws();
    if files.is_empty() {
        eprintln!("SKIP: no data repository and no MZLAB_RAW_FIRST");
        return;
    }
    let mut fast = 0;
    for p in &files {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let ok = check(&name, &|| file_set(p));
        eprintln!("{name}: {}", if ok { "one read" } else { "reader" });
        fast += usize::from(ok);
    }
    assert!(fast > 0, "no file took the one-read path");
}
