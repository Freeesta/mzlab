//! The shape gates of the low-resolution Dig (`min_half`, `max_fwhm`, `max_asym`, `mzlab_core::shape_gates`) on the synthetic series: all off is
//! the bytes of a Dig without them, a gate a peak misses makes its cell forced with its numbers and the failed check, a value out of range is
//! refused before a file is read.

use mzlab_feat::legacy::lr::{self, detail::detail, summary::summary};
use serde_json::Value;

mod common;
use common::*;

fn sum(d: &lr::LrDig) -> Value {
    serde_json::from_str(&summary(d, "{}")).unwrap()
}

fn parent_points(v: &Value) -> Vec<Value> {
    v["rows"][0]["points"].as_array().unwrap().clone()
}

#[test]
fn gates_off_are_the_bytes_of_a_dig_without_them() {
    let (files, idxs) = series();
    let none = summary(&dig_with(&files, PARENT, "{}", &idxs), "{}");
    let zeros = r#"{"min_half": 0, "max_fwhm": 0, "max_asym": 0}"#;
    let off = summary(&dig_with(&files, PARENT, zeros, &idxs), "{}");
    assert!(none == off, "gates at 0 changed the Dig bytes");
    assert!(!none.contains("shape_checks") && !none.contains("min_half"));
}

#[test]
fn a_missed_gate_keeps_the_numbers_and_makes_the_cell_forced_with_its_check() {
    let (files, idxs) = series();
    let off = sum(&dig_with(&files, PARENT, "{}", &idxs));
    let d = dig_with(&files, PARENT, r#"{"min_half": 200}"#, &idxs);
    let on = sum(&d);
    assert_eq!(on["settings"]["min_half"], 200);
    assert_eq!(on["settings"]["max_asym"], 0.0);
    let (a, b) = (parent_points(&off), parent_points(&on));
    let detected = a.iter().filter(|p| p["state"] == "detected").count();
    assert!(detected >= 3, "the parent is detected in the series: {a:?}");
    for (p, q) in a.iter().zip(&b) {
        // the area of a cell never moves with a gate; only its word does
        assert_eq!(p["area"], q["area"], "{q}");
        assert_ne!(
            q["state"], "detected",
            "no peak has 200 scans over half height: {q}"
        );
        let cs = q["shape_checks"].as_array().unwrap();
        if p["state"] == "detected" {
            assert_eq!(q["state"], "forced", "{q}");
            assert_eq!(cs.len(), 3, "{q}");
            assert_eq!(cs[0]["name"], "half_pts");
            assert_eq!(cs[0]["limit"], 200.0);
            assert_eq!(cs[0]["op"], ">=");
            assert_eq!(cs[0]["pass"], false);
            // a gate that is off lists its measured value, judged by nothing
            assert!(
                cs[1]["value"].as_f64().unwrap() > 0.0 && cs[1]["limit"].is_null(),
                "{q}"
            );
            assert_eq!(cs[1]["pass"], true);
        }
    }
    // the detail of the page (one row per file) carries the same checks
    let det: Value = serde_json::from_str(&detail(&d, 0, |k| Ok(open(&idxs[k]))).unwrap()).unwrap();
    for (r, q) in det["rows"].as_array().unwrap().iter().zip(&b) {
        assert_eq!(r["shape_checks"], q["shape_checks"], "{r}");
    }
}

#[test]
fn a_gate_every_peak_passes_changes_no_state_and_lists_its_checks() {
    let (files, idxs) = series();
    let off = sum(&dig_with(&files, PARENT, "{}", &idxs));
    let on = sum(&dig_with(
        &files,
        PARENT,
        r#"{"max_asym": 50, "min_half": 1}"#,
        &idxs,
    ));
    for (p, q) in parent_points(&off).iter().zip(&parent_points(&on)) {
        assert_eq!(p["state"], q["state"], "{q}");
        if p["state"] == "detected" {
            let cs = q["shape_checks"].as_array().unwrap();
            assert!(cs.iter().all(|c| c["pass"] == true), "{q}");
        }
    }
}

#[test]
fn a_gate_out_of_range_is_refused_before_a_file_is_read() {
    let (files, _) = series();
    for bad in [
        r#"{"max_asym": 0.5}"#,
        r#"{"min_half": -1}"#,
        r#"{"min_half": 2.5}"#,
        r#"{"max_fwhm": "wide"}"#,
    ] {
        let e = lr::dig(&files, PARENT, bad, b"", "", &mut |_| -> Result<
            mzlab_core::idxread::Index<Vec<u8>>,
            String,
        > {
            panic!("no file is read for a bad gate")
        })
        .err()
        .unwrap();
        assert!(e.starts_with("err.peak.shapeGate name="), "{bad}: {e}");
    }
}
