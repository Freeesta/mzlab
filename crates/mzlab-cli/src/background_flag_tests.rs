//! `--background SPEC` of `trace xic` and `peak table`: the points are the engine's corrected values, the evidence says what was found,
//! and `peak table --traces RAW --background SPEC` is byte for byte `peak table --traces CORRECTED` (the same engine function behind both).
use crate::extract::tests::{doc_points, mzml_file, run};

fn ok(o: crate::Outcome) -> (String, String) {
    assert_eq!(o.code, 0, "{}", o.stderr);
    (String::from_utf8(o.stdout).unwrap(), o.stderr)
}

fn ys(doc: &str) -> Vec<f64> {
    doc_points(doc)
        .iter()
        .map(|p| p.1.parse().unwrap())
        .collect()
}

#[test]
fn xic_points_are_the_corrected_values_with_evidence() {
    let (d, f) = mzml_file("bg_xic");
    let (raw, _) = ok(run(&["trace", "xic", &f, "--mz", "300", "--da", "0.4"]));
    let (cor, err) = ok(run(&[
        "trace",
        "xic",
        &f,
        "--mz",
        "300",
        "--da",
        "0.4",
        "--background",
        "mean:0-1000",
    ]));
    let (r, c) = (ys(&raw), ys(&cor));
    let mean = r.iter().sum::<f64>() / r.len() as f64;
    assert_eq!(r.len(), c.len());
    assert!(r
        .iter()
        .zip(&c)
        .all(|(a, b)| (a - mean - b).abs() < 1e-9 * a.abs().max(1.0)));
    assert!(
        cor.contains("\"background\":{\"params\":{\"mode\":\"mean\""),
        "{cor}"
    );
    assert!(
        cor.contains("\"applied\":true") && err.contains("background: xic:300"),
        "{err}"
    );
    assert!(!raw.contains("\"background\""), "no flag, no member");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn bad_specs_and_the_ions_scale_are_usage_errors() {
    let (d, f) = mzml_file("bg_bad");
    for spec in ["snip", "mean:3-1", "line:1-2"] {
        let o = run(&[
            "trace",
            "xic",
            &f,
            "--mz",
            "300",
            "--da",
            "0.4",
            "--background",
            spec,
        ]);
        assert_ne!(o.code, 0, "{spec}");
    }
    let o = run(&[
        "trace",
        "xic",
        &f,
        "--mz",
        "300",
        "--da",
        "0.4",
        "--background",
        "auto",
        "--ions",
    ]);
    assert_ne!(o.code, 0);
    assert!(o.stderr.contains("--ions"), "{}", o.stderr);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn peak_table_with_the_flag_equals_the_table_of_the_corrected_trace() {
    let (d, f) = mzml_file("bg_table");
    let (raw, _) = ok(run(&["trace", "xic", &f, "--mz", "300", "--da", "0.4"]));
    let (cor, _) = ok(run(&[
        "trace",
        "xic",
        &f,
        "--mz",
        "300",
        "--da",
        "0.4",
        "--background",
        "median:0-1000",
    ]));
    let (rp, cp) = (d.join("raw.json"), d.join("cor.json"));
    std::fs::write(&rp, raw).unwrap();
    std::fs::write(&cp, cor).unwrap();
    let (rp, cp) = (
        rp.to_string_lossy().into_owned(),
        cp.to_string_lossy().into_owned(),
    );
    let (a, log) = ok(run(&[
        "peak",
        "table",
        "--traces",
        &rp,
        "--auto",
        "--background",
        "median:0-1000",
    ]));
    let (b, _) = ok(run(&["peak", "table", "--traces", &cp, "--auto"]));
    assert_eq!(a, b);
    assert!(log.contains("background: {\"mode\":\"median\""), "{log}");
    let _ = std::fs::remove_dir_all(d);
}
