#![cfg(feature = "thermo")]
//! The parent of an MSn scan of the `.raw` is the last scan of the level above before it; a run with none (`--all-ms2`: SRM-only or PRM-only runs look
//! like this) names no parent. The cost per scan is pinned by the unit tests of `extra::parents` (one pass, no walk of the scans before).
mod common_thermo_hr;
use common_thermo_hr::{folder, generate, reader_of};

#[test]
fn a_run_of_only_ms2_scans_names_no_parent() {
    let d = folder("parent_all_ms2");
    let f = d.join("hr.raw");
    generate(
        &f,
        &[
            "--scans",
            "300",
            "--peaks",
            "20",
            "--ms2-peaks",
            "10",
            "--all-ms2",
        ],
    );
    let b = std::fs::read(&f).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    let mut l = reader_of(b);
    let n = l.index(0).expect("index").len();
    assert_eq!(n, 300);
    for k in 0..n {
        let s = l.scan(0, k).expect("scan");
        let e = l.scan_extra(0, k, &s);
        assert!(
            e.precursors.iter().all(|p| p.spectrum_ref.is_none()),
            "scan {k}"
        );
    }
}

#[test]
fn the_parent_is_the_last_scan_of_the_level_above() {
    let d = folder("parent_cycle");
    let f = d.join("hr.raw");
    generate(&f, &["--scans", "9", "--ms2", "2", "--seed", "5"]);
    let b = std::fs::read(&f).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    let mut l = reader_of(b);
    let idx = l.index(0).expect("index").to_vec();
    for (k, want) in [(1, 0), (2, 0), (4, 3), (5, 3), (7, 6), (8, 6)] {
        let s = l.scan(0, k).expect("scan");
        let e = l.scan_extra(0, k, &s);
        assert_eq!(
            e.precursors[0].spectrum_ref.as_deref(),
            Some(idx[want].id.as_str()),
            "scan {k}"
        );
    }
}
