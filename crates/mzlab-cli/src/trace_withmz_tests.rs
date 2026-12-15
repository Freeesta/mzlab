//! `trace chrom --with-mz`: the base-peak m/z of every point of a bpc trace (`withmz=1` of `/api/chrom`) beside its intensity, cut and thinned with the points.

use super::text;
use crate::extract::tests::{doc_points, mzml_file, run};

fn arr<'a>(doc: &'a str, key: &str) -> Vec<&'a str> {
    crate::extract::tokens(doc, key).unwrap_or_default()
}

#[test]
fn with_mz_adds_an_array_as_long_as_the_trace_and_the_base_peak_is_the_big_ion() {
    let (_d, p) = mzml_file("with_mz");
    let doc = text(run(&[
        "trace",
        "chrom",
        &p,
        "--id",
        "bpc",
        "--with-mz",
        "--whole",
    ]));
    let (pts, mz) = (doc_points(&doc), arr(&doc, "mz"));
    let y: Vec<&str> = pts.iter().map(|p| p.1.as_str()).collect();
    assert!(!y.is_empty());
    assert_eq!(y.len(), mz.len());
    let top = y
        .iter()
        .enumerate()
        .max_by(|a, b| {
            let v = |s: &str| s.parse::<f64>().unwrap_or(f64::MIN);
            v(a.1).total_cmp(&v(b.1))
        })
        .unwrap()
        .0;
    assert!(
        (mz[top].parse::<f64>().unwrap() - 241.3).abs() < 0.01,
        "{}",
        mz[top]
    );
}

#[test]
fn the_default_answer_has_no_mz_and_keeps_its_bytes() {
    let (_d, p) = mzml_file("with_mz_off");
    let doc = text(run(&["trace", "chrom", &p, "--id", "bpc"]));
    assert!(!doc.contains("\"mz\""));
}

#[test]
fn thinning_and_the_window_keep_the_mz_aligned_with_the_points() {
    let (_d, p) = mzml_file("with_mz_cut");
    for extra in [&["--n", "20"][..], &["--rt", "2,4", "--whole"][..]] {
        let mut args = vec!["trace", "chrom", p.as_str(), "--id", "bpc", "--with-mz"];
        args.extend_from_slice(extra);
        let doc = text(run(&args));
        assert_eq!(doc_points(&doc).len(), arr(&doc, "mz").len(), "{extra:?}");
    }
}

#[test]
fn csv_gets_a_third_column_and_a_trace_without_base_peaks_is_a_usage_error() {
    let (d, p) = mzml_file("with_mz_csv");
    let csv = text(run(&[
        "trace",
        "chrom",
        &p,
        "--id",
        "bpc",
        "--with-mz",
        "--format",
        "csv",
    ]));
    assert!(csv.starts_with("rt_min,intensity,mz\n"), "{csv}");
    assert!(csv.lines().skip(1).all(|l| l.split(',').count() == 3));
    let o = run(&["trace", "chrom", &p, "--id", "tic", "--with-mz"]);
    assert_eq!(o.code, 2, "{}", o.stderr);
    let _ = std::fs::remove_dir_all(d);
}
