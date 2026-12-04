//! The shape classes of `raw profile` on hand-made series (one per class, with the threshold that decides each), the Spearman rho with ties, and
//! the route: series by role and `series`, order by time, the sigma and upper limit of the rows, the files not in `samples/1` and the refusals.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;

fn class(y: &[f64]) -> Class {
    let peak: Vec<bool> = y.iter().map(|v| *v > 0.0).collect();
    classify(y, &peak, &Shape::default())
}

#[test]
fn each_class_from_a_series_made_for_it() {
    assert_eq!(class(&[0.0, 0.0, 0.0]).shape, "absent");
    assert_eq!(class(&[0.0, 5.0, 0.0, 0.0, 7.0, 0.0]).shape, "sporadic");
    assert_eq!(class(&[100.0, 120.0, 110.0, 130.0]).shape, "flat");
    assert_eq!(class(&[0.0, 10.0, 40.0, 80.0, 100.0]).shape, "rise");
    let d = class(&[1000.0, 200.0, 40.0, 8.0]);
    assert_eq!(d.shape, "decay");
    assert_eq!(d.fold_per_step, Some(5.0));
    assert_eq!(class(&[0.0, 50.0, 100.0, 60.0, 10.0]).shape, "rise_fall");
    assert_eq!(class(&[100.0, 10.0, 90.0, 5.0, 100.0]).shape, "irregular");
}

#[test]
fn the_rule_names_the_values_and_thresholds() {
    let c = class(&[0.0, 10.0, 40.0, 80.0, 100.0]);
    assert_eq!(
        c.rule,
        "peak at 4 of 5 points; rho 1 >= rho_min 0.8; last 1 of max >= 1 - end_frac 0.8 -> rise"
    );
    assert_eq!(c.rho, Some(1.0));
    // a stricter flat ratio turns the flat series into an irregular one, with the number shown
    let s = Shape {
        flat_ratio: 1.2,
        ..Shape::default()
    };
    let y = [100.0, 130.0, 110.0, 120.0];
    let c = classify(&y, &[true; 4], &s);
    assert_ne!(c.shape, "flat");
    assert!(c.rule.contains("max/min 1.3"), "{}", c.rule);
    // two consecutive peaks are never sporadic
    assert_ne!(
        class(&[0.0, 0.0, 0.0, 5.0, 6.0, 0.0, 0.0]).shape,
        "sporadic"
    );
}

#[test]
fn spearman_uses_average_ranks() {
    assert_eq!(spearman(&[1.0, 2.0]), None);
    assert_eq!(spearman(&[3.0, 3.0, 3.0]), None);
    assert_eq!(spearman(&[3.0, 2.0, 1.0]), Some(-1.0));
    let r = spearman(&[0.0, 0.0, 1.0, 2.0]).unwrap();
    assert!((r - 0.9486832980505138).abs() < 1e-12, "{r}");
}

fn answer(verdict: &str, area: f64) -> String {
    format!(
        r#"{{"ms_level":1,"scan_time_s":0.6,"ion_quantum":{{"cps":200}},"rows":[{{"mz":250,"verdict":"{verdict}","area":{area},"height":{h},"counts_sigma":2.5,"ul_alpha":0.05,"ul_area":{ul}}}]}}"#,
        h = area / 10.0,
        ul = if verdict == "nothing" { "36.4" } else { "null" }
    )
}

/// Series A at 1, 2 and 3 h and three washes without a time, written by `samples::to_json` (the document `sample table` writes).
fn samples_doc() -> String {
    let mut cs = Vec::new();
    for (i, (f, t)) in [
        ("A2.mzML", Some(2.0)),
        ("A1.mzML", Some(1.0)),
        ("A3.mzML", Some(3.0)),
        ("W1.mzML", None),
        ("W2.mzML", None),
        ("W3.mzML", None),
    ]
    .iter()
    .enumerate()
    {
        let mut c = Sample::new(f, "", i as u32 + 1);
        if t.is_some() {
            c.series = "A".into();
            c.set_time(*t, "h");
        } else {
            c.kind = "blank".into();
            c.blank_kind = Some("wash".into());
        }
        cs.push(c);
    }
    crate::samples::to_json(&cs)
}

fn route(query: &str, files: &[(&str, &str, f64)]) -> Result<String> {
    let a: Vec<String> = files
        .iter()
        .map(|(f, v, x)| format!(r#"{{"file":"{f}","answer":{}}}"#, answer(v, *x)))
        .collect();
    route_json(&format!("[{}]", a.join(",")), &samples_doc(), query)
}

#[test]
fn the_route_orders_by_time_and_keeps_washes_apart() {
    let files = [
        ("A3.mzML", "peak", 900.0),
        ("A1.mzML", "nothing", 0.0),
        ("A2.mzML", "peak", 500.0),
        ("W1.mzML", "peak", 1000.0),
        ("W2.mzML", "peak", 200.0),
        ("W3.mzML", "peak", 40.0),
        ("X.mzML", "peak", 1.0),
    ];
    let v = parse(route("", &files).unwrap().as_bytes()).unwrap();
    assert_eq!(v.get("schema").unwrap().str(), Some(SCHEMA));
    let rows = v.get("rows").unwrap().arr();
    let names: Vec<&str> = rows
        .iter()
        .map(|r| r.get("file").unwrap().str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["A1.mzML", "A2.mzML", "A3.mzML", "W1.mzML", "W2.mzML", "W3.mzML"]
    );
    // sigma = counts_sigma x quantum x scan time; the upper limit only on a nothing row
    assert_eq!(rows[1].get("sigma").unwrap().f64(), Some(300.0));
    assert_eq!(rows[0].get("ul").unwrap().f64(), Some(36.4));
    assert!(rows[1].get("ul").unwrap().is_null());
    let s = v.get("series").unwrap().arr();
    assert_eq!(s[0].get("shape").unwrap().str(), Some("rise"));
    assert_eq!(s[0].get("x").unwrap().str(), Some("time_min"));
    assert_eq!(s[1].get("role").unwrap().str(), Some("wash"));
    assert_eq!(s[1].get("x").unwrap().str(), Some("injection_order"));
    assert_eq!(s[1].get("shape").unwrap().str(), Some("decay"));
    assert_eq!(s[1].get("fold_per_step").unwrap().f64(), Some(5.0));
    let w = v.get("warnings").unwrap().arr();
    assert_eq!(
        w[0].get("key").unwrap().str(),
        Some("warn.raw.profile.notInSamples")
    );
    // height: the same order, no sigma and no upper limit
    let h = parse(route("quantity=height", &files).unwrap().as_bytes()).unwrap();
    assert_eq!(h.get("quantity").unwrap().str(), Some("height"));
    assert!(h.get("rows").unwrap().arr()[1]
        .get("sigma")
        .unwrap()
        .is_null());
}

#[test]
fn the_route_refuses_bad_values_and_several_masses() {
    for q in [
        "quantity=volume",
        "rho_min=0",
        "rho_min=1.5",
        "end_frac=1",
        "inner_frac=0",
        "flat_ratio=0.9",
    ] {
        assert_eq!(
            route(q, &[]).unwrap_err().key,
            "err.raw.profile.param",
            "{q}"
        );
    }
    let two = r#"[{"file":"A1.mzML","answer":{"rows":[{"verdict":"peak"},{"verdict":"peak"}]}}]"#;
    assert_eq!(
        route_json(two, &samples_doc(), "").unwrap_err().key,
        "err.raw.profile.oneMass"
    );
    assert!(route_json("[]", "{}", "").is_err());
}
