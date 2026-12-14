//! `spectrum residual`: a synthetic mix minus its reference through the selection of `spectrum compare`, the stderr notes and a refused parameter.

use mzlab_core::json::Value;

use super::compare_tests::{doc, mzml, sample};
use crate::extract::tests::run;

/// A missing input of `spectrum residual` (contract_tests.rs): exit 4.
pub(crate) const MISSING: &[&[&str]] = &[&[
    "spectrum",
    "residual",
    "/nonexistent/x.mzML",
    "--a-rt",
    "1",
    "--b-rt",
    "1",
]];

#[test]
fn a_mix_minus_its_reference_leaves_the_other_compound() {
    // reference: 80 (50), 120 (100); the mix adds 95 (60) and 200 more counts at 120
    let (d1, a) = mzml(
        "resid_a",
        "a.mzML",
        &sample(200.1, 30.0, &[(80.0, 50.0), (95.0, 60.0), (120.0, 300.0)]),
    );
    let (d2, b) = mzml(
        "resid_b",
        "b.mzML",
        &sample(200.1, 30.0, &[(80.0, 50.0), (120.0, 100.0)]),
    );
    let (v, err) = doc(&["spectrum", "residual", &a, &b, "--a-rt", "1", "--b-rt", "1"]);
    assert_eq!(v.get("schema").and_then(Value::str), Some("residual/1"));
    let c = v.get("counts").unwrap();
    for (k, n) in [("explained", 1.0), ("shared", 1.0), ("left", 1.0)] {
        assert_eq!(c.get(k).and_then(Value::f64), Some(n), "{k}");
    }
    assert_eq!(v.get("search_offered").and_then(Value::bool), Some(true));
    assert!(
        err.contains("note: scale 1 (fitted, 1 pairs used of 2)"),
        "{err}"
    );
    let o = run(&[
        "spectrum", "residual", &a, &b, "--a-rt", "1", "--b-rt", "1", "--set", "nope=1",
    ]);
    assert_ne!(o.code, 0);
    assert!(o.stderr.contains("nope"), "{}", o.stderr);
    for d in [d1, d2] {
        let _ = std::fs::remove_dir_all(d);
    }
}
