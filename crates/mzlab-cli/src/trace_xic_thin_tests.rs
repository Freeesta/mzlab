//! `trace xic --n` on a long full-scan run: one trace, a `trace-set/1` (with the `ions` member thinned by the same indices) and the wide CSV (the
//! union of the rows each column keeps); without `--n` the bytes do not change and a big trace only gets the stderr hint. Sizes are pinned.

use mzlab_core::json::parse;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

use crate::extract::tests::{dir, doc_points, run};

/// An mzML of `n` MS1 scans: ion 241.3 with an apex at the middle, ion 300 with an apex at a quarter, and a noisy floor.
fn long_scan(n: usize) -> (std::path::PathBuf, String) {
    let d = dir("xic_thin");
    let mut w = MzmlWriter::new(Vec::new(), &Header::default()).unwrap();
    w.open_spectra(n).unwrap();
    for i in 0..n {
        let rt = i as f64 * 0.001;
        let g =
            |c: f64, a: f64| 500.0 + (i % 5) as f64 + a * (-((i as f64 - c) / 40.0).powi(2)).exp();
        let mid = n as f64 / 2.0;
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt,
            polarity: 1,
            profile: false,
            filter: "+ p ESI Q1MS [100.000-400.000]".into(),
            precursor: None,
            mz: vec![241.3, 300.0],
            intensity: vec![g(mid, 5.0e4) as f32, g(mid / 2.0, 2.0e4) as f32],
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    let f = d.join("long.mzML");
    std::fs::write(&f, w.finish().unwrap()).unwrap();
    (d, f.to_string_lossy().into_owned())
}

fn text(o: crate::Outcome) -> (String, String) {
    assert_eq!(o.code, 0, "{}", o.stderr);
    (String::from_utf8(o.stdout).unwrap(), o.stderr)
}

/// The kept points are tokens of the whole trace, in time order, and the apex survives.
fn subset(kept: &[(String, String)], all: &[(String, String)]) {
    let mut at = 0;
    for k in kept {
        at += all[at..]
            .iter()
            .position(|a| a == k)
            .expect("a point of the whole trace")
            + 1;
    }
    let top = |v: &[(String, String)]| {
        v.iter()
            .map(|x| x.1.parse::<f64>().unwrap())
            .fold(f64::MIN, f64::max)
    };
    assert_eq!(top(kept), top(all));
}

#[test]
fn n_thins_one_xic_and_logs_it() {
    let (d, p) = long_scan(6000);
    let base = ["trace", "xic", p.as_str(), "--mz", "241.3", "--da", "0.2"];
    // without a flag the default cap (2000) leaves a trace of 6000 points at 4000 and says how to get the rest
    let (dflt, err) = text(run(&base));
    assert!(
        err.contains("trace xic: default cap 2000 kept 4000 of 6000 points (2000 dropped); --whole keeps every point"),
        "{err}"
    );
    assert!(dflt.contains("\"points_dropped\":2000,\"cap\":\"default\"}"));
    let (whole, err) = text(run(&[&base[..], &["--whole"]].concat()));
    assert_eq!(err, "");
    assert!(!whole.contains("\"thinning\""));
    let all = doc_points(&whole);
    assert_eq!(all.len(), 6000);
    assert!(whole.len() > 70_000, "{}", whole.len());

    let (thin, err) = text(run(&[&base[..], &["--n", "300"]].concat()));
    assert!(
        err.contains("trace xic: --n 300 kept 600 of 6000 points (5400 dropped)"),
        "{err}"
    );
    assert!(
        thin.contains("\"thinning\":{\"max_points_per_extreme\":300,\"points_before\":6000,\"points_kept\":600,\"points_dropped\":5400}"),
        "{}",
        &thin[thin.len().saturating_sub(300)..]
    );
    assert!(thin.len() < 12_000, "{}", thin.len());
    let kept = doc_points(&thin);
    assert_eq!(kept.len(), 600);
    subset(&kept, &all);

    let csv = run(&[&base[..], &["--n", "300", "--format", "csv"]].concat());
    assert_eq!(String::from_utf8(csv.stdout).unwrap().lines().count(), 601);
    // the plan names the cap; 0 is a usage error
    let (plan, _) = text(run(&[&base[..], &["--n", "300", "--dry-run"]].concat()));
    assert!(
        plan.contains("\"n_traces\":1,\"max_points_per_extreme\":300,"),
        "{plan}"
    );
    assert_eq!(run(&[&base[..], &["--n", "0"]].concat()).code, 2);
    assert_eq!(run(&[&base[..], &["--n", "9", "--whole"]].concat()).code, 2);
    let (plan, _) = text(run(&[&base[..], &["--dry-run"]].concat()));
    assert!(
        plan.contains("\"max_points_per_extreme\":2000,\"cap\":\"default\""),
        "{plan}"
    );
    let (plan, _) = text(run(&[&base[..], &["--whole", "--dry-run"]].concat()));
    assert!(plan.contains("\"cap\":\"whole\""), "{plan}");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn n_thins_every_trace_of_a_set_and_the_ions_with_them() {
    let (d, p) = long_scan(6000);
    let base = [
        "trace",
        "xic",
        p.as_str(),
        "--mz",
        "241.3,300",
        "--da",
        "0.2",
        "--ions",
        "--scan-type",
        "sim",
        "--set",
        "dwell_ms=10",
    ];
    let (whole, _) = text(run(&[&base[..], &["--whole"]].concat()));
    let (thin, err) = text(run(&[&base[..], &["--n", "200"]].concat()));
    assert!(
        err.contains("trace xic: --n 200 kept 800 of 12000 points over 2 traces (11200 dropped)"),
        "{err}"
    );
    assert!(
        thin.len() < whole.len() / 10,
        "{} of {}",
        thin.len(),
        whole.len()
    );
    let (w, t) = (
        parse(whole.trim().as_bytes()).unwrap(),
        parse(thin.trim().as_bytes()).unwrap(),
    );
    for k in 0..2 {
        let a = w.get("traces").unwrap().at(k).unwrap();
        let b = t.get("traces").unwrap().at(k).unwrap();
        let pts = |v: &mzlab_core::json::Value, m: &str| v.get(m).unwrap().arr().len();
        assert_eq!((pts(a, "points"), pts(a, "ions")), (6000, 6000));
        // the ions member keeps the indices of the points: one per kept point
        assert_eq!((pts(b, "points"), pts(b, "ions")), (400, 400));
    }
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn n_on_the_wide_csv_keeps_the_rows_any_column_keeps() {
    let (d, p) = long_scan(6000);
    let base = [
        "trace",
        "xic",
        p.as_str(),
        "--mz",
        "241.3,300",
        "--da",
        "0.2",
        "--format",
        "csv",
    ];
    let (whole, _) = text(run(&base));
    let (thin, err) = text(run(&[&base[..], &["--n", "200"]].concat()));
    let rows: Vec<&str> = thin.lines().collect();
    assert_eq!(rows[0], "rt_min,xic:241.3,xic:300");
    // each column keeps at most 400 rows; their union is between 400 and 800 and every kept row is a row of the whole table
    let n = rows.len() - 1;
    assert!((400..=800).contains(&n), "{n}");
    assert!(
        err.contains(&format!("trace xic: --n 200 kept {n} of 6000 rows")),
        "{err}"
    );
    let all: std::collections::HashSet<&str> = whole.lines().collect();
    assert!(rows.iter().all(|r| all.contains(r)));
    for col in 1..3 {
        let top = |t: &str| {
            t.lines()
                .skip(1)
                .map(|l| l.split(',').nth(col).unwrap().parse::<f64>().unwrap())
                .fold(f64::MIN, f64::max)
        };
        assert_eq!(top(&thin), top(&whole), "column {col}");
    }
    let _ = std::fs::remove_dir_all(d);
}
