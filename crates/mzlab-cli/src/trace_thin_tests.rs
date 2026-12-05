//! `trace chrom --n` on a long SRM channel: every trace is thinned with the analog route's own reduction (`reduce_minmax`), the kept points are the
//! route's tokens, the evidence and the standard error log what was kept and dropped, and the sizes of both answers are pinned.

use super::{b64, text};
use crate::extract::tests::{dir, doc_points, run};

/// An mzML with one SRM transition of `n` points (a slow ramp with a peak in the middle).
fn long_srm(n: usize) -> (std::path::PathBuf, String) {
    let d = dir("trace_thin");
    let t: Vec<f64> = (0..n).map(|i| i as f64 * 0.001).collect();
    let y: Vec<f64> = (0..n)
        .map(|i| {
            100.0 + (i % 7) as f64 + 5.0e4 * (-((i as f64 - n as f64 / 2.0) / 40.0).powi(2)).exp()
        })
        .collect();
    let arr = |acc: &str, v: &[f64]| {
        format!("<binaryDataArray encodedLength=\"1\"><cvParam accession=\"MS:1000523\" name=\"64-bit float\"/><cvParam accession=\"{acc}\" name=\"x\"/><binary>{}</binary></binaryDataArray>", b64(v))
    };
    let xml = format!(
        "<mzML><run><chromatogramList count=\"1\"><chromatogram index=\"0\" id=\"SRM SIC Q1=364.1 Q3=194.1 CE=20 sample=1\" defaultArrayLength=\"{n}\"><cvParam accession=\"MS:1001473\" name=\"x\"/><binaryDataArrayList count=\"2\">{}{}</binaryDataArrayList></chromatogram></chromatogramList></run></mzML>",
        arr("MS:1000595", &t),
        arr("MS:1000515", &y)
    );
    let f = d.join("long.mzML");
    std::fs::write(&f, xml).unwrap();
    (d, f.to_string_lossy().into_owned())
}

#[test]
fn n_thins_an_srm_trace_and_logs_the_points_kept_and_dropped() {
    let (d, p) = long_srm(20_000);
    let id = "srm:364.1>194.1";
    let whole = run(&["trace", "chrom", &p, "--id", id]);
    // a whole trace keeps its bytes and gets the hint on the standard error only
    assert!(
        whole.stderr.contains("20000 points; --n N"),
        "{}",
        whole.stderr
    );
    let whole = text(whole);
    assert!(!whole.contains("\"thinning\""));
    let all = doc_points(&whole);
    assert_eq!(all.len(), 20_000);
    assert!(whole.len() > 240_000, "{}", whole.len());

    let o = run(&["trace", "chrom", &p, "--id", id, "--n", "500"]);
    assert!(
        o.stderr
            .contains("--n 500 kept 1000 of 20000 points (19000 dropped)"),
        "{}",
        o.stderr
    );
    let thin = text(o);
    assert!(
        thin.contains("\"thinning\":{\"max_points_per_extreme\":500,\"points_before\":20000,\"points_kept\":1000,\"points_dropped\":19000}"),
        "{}",
        &thin[thin.len().saturating_sub(400)..]
    );
    assert!(thin.len() < 20_000, "{}", thin.len());
    let kept = doc_points(&thin);
    assert_eq!(kept.len(), 1000);
    // the kept points are tokens of the whole answer, in time order, and the apex survives
    let mut at = 0;
    for k in &kept {
        at += all[at..]
            .iter()
            .position(|a| a == k)
            .expect("a kept point of the whole trace")
            + 1;
    }
    let top = |v: &[(String, String)]| {
        v.iter()
            .map(|x| x.1.parse::<f64>().unwrap())
            .fold(f64::MIN, f64::max)
    };
    assert_eq!(top(&kept), top(&all));

    // --rt first, then --n over the window; a window smaller than 2N is kept whole and says so
    let w = text(run(&[
        "trace", "chrom", &p, "--id", id, "--rt", "5,6", "--n", "2000",
    ]));
    assert!(
        w.contains("\"points_before\":1001,\"points_kept\":1001,\"points_dropped\":0"),
        "{}",
        &w[w.len() - 300..]
    );
    // the CSV is thinned the same way (the log is on the standard error)
    let csv = run(&[
        "trace", "chrom", &p, "--id", id, "--n", "500", "--format", "csv",
    ]);
    assert_eq!(String::from_utf8(csv.stdout).unwrap().lines().count(), 1001);
    assert_eq!(run(&["trace", "chrom", &p, "--id", id, "--n", "0"]).code, 2);
    let _ = std::fs::remove_dir_all(d);
}
