//! `table.trend@1` (`trend/1`) on an invented time course: rising, falling, flat and noisy rows, the number of points behind each trend, the fit only with
//! enough points, a two-point (before/after) condition, the weights of `--set`, the level part from an `annot/1`, and the same bytes on every run.

use mzlab_core::json::{parse, Value};
use mzlab_core::jsonb::num;
use mzlab_core::samples::{to_json, Sample};
use mzlab_feat::flow_trend::trend_text;
use mzlab_feat::recipe::Recipe;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};

/// name, kind, series, time in minutes
const FILES: [(&str, &str, &str, Option<f64>); 8] = [
    ("T0", "t0", "", Some(0.0)),
    ("BLK", "blank", "", None),
    ("A_10", "sample", "A", Some(10.0)),
    ("A_10b", "sample", "A", Some(10.0)),
    ("A_30", "sample", "A", Some(30.0)),
    ("A_60", "sample", "A", Some(60.0)),
    ("A_120", "sample", "A", Some(120.0)),
    ("B_60", "sample", "B", Some(60.0)),
];

/// Areas in the order of `FILES`; the blank holds 1e3 of noise, so the pseudocount is 3e3.
const ROWS: [(&str, [f64; 8]); 5] = [
    ("rising", [0.0, 1e3, 2e4, 2e4, 6e4, 2e5, 8e5, 0.0]),
    ("falling", [1e6, 1e3, 8e5, 8e5, 4e5, 1e5, 2e4, 9e5]),
    ("flat", [5e5, 1e3, 5e5, 5e5, 5e5, 5e5, 5e5, 5e5]),
    ("noisy", [1e5, 1e3, 4e5, 4e5, 5e4, 6e5, 2e5, 1e5]),
    ("b_only", [1e4, 1e3, 1e4, 1e4, 1e4, 1e4, 1e4, 5e5]),
];

fn inputs() -> (Vec<u8>, Vec<u8>) {
    let mut t = Aligned::with_capacity(FILES.len(), ROWS.len());
    for (i, (_, areas)) in ROWS.iter().enumerate() {
        t.mz.push(250.0 + i as f64);
        t.rt.push(4.0 + i as f64 * 0.2);
        for &a in areas {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(4.0);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    let origin = Origin {
        inputs: FILES
            .iter()
            .map(|f| (f.0.to_string(), String::new()))
            .collect(),
        ..Origin::default()
    };
    let samples: Vec<Sample> = FILES
        .iter()
        .enumerate()
        .map(|(i, (name, kind, series, time))| {
            let mut s = Sample::new(name, "", i as u32 + 1);
            s.kind = kind.to_string();
            s.series = series.to_string();
            s.set_time(*time, "min");
            s
        })
        .collect();
    (
        write_table(&t, &Recipe::default(), &origin),
        to_json(&samples).into_bytes(),
    )
}

fn run(params: &[(String, Value)], levels: Option<&[u8]>) -> Value {
    let (table, samples) = inputs();
    parse(
        trend_text(params, "table.mzfeat", &table, Some(&samples), levels)
            .unwrap()
            .as_bytes(),
    )
    .unwrap()
}

fn row(d: &Value, i: usize) -> &Value {
    &d.get("rows").unwrap().arr()[i]
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::str).unwrap()
}

fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::f64).unwrap()
}

#[test]
fn rising_falling_flat_and_noisy_rows_get_their_direction_and_a_rank() {
    let d = run(&[], None);
    let dirs: Vec<&str> = (0..4).map(|i| s(row(&d, i), "direction")).collect();
    assert_eq!(dirs, ["rising", "falling", "flat", "flat"]);
    // the two clean courses come first; the flat row last among the A rows
    assert!(f(row(&d, 0), "rank") <= 2.0 && f(row(&d, 1), "rank") <= 2.0);
    assert!(f(row(&d, 2), "priority") < f(row(&d, 3), "priority"));
    assert_eq!(f(row(&d, 0), "rho"), 1.0);
    assert_eq!(f(row(&d, 1), "rho"), -1.0);
    let noisy = row(&d, 3).get("parts").unwrap();
    assert!(
        f(noisy, "trend") < 0.5,
        "a noisy course is not a strong trend"
    );
    let mut ranks: Vec<i64> = (0..ROWS.len())
        .map(|i| f(row(&d, i), "rank") as i64)
        .collect();
    ranks.sort();
    assert_eq!(ranks, [1, 2, 3, 4, 5]);
    let c = d.get("counts").unwrap();
    assert_eq!(
        (f(c, "rising"), f(c, "falling"), f(c, "flat")),
        (2.0, 1.0, 2.0)
    );
}

#[test]
fn the_points_behind_a_trend_are_shown_and_a_two_point_change_has_no_fit() {
    let d = run(&[], None);
    let a = row(&d, 0);
    assert_eq!((s(a, "condition"), f(a, "n_points")), ("A", 5.0));
    assert_eq!(a.get("few_points").unwrap().bool(), Some(false));
    let fit = a.get("fit").unwrap();
    assert!(f(fit, "slope_log2_per_min") > 0.0 && f(fit, "r2") > 0.8);
    // b_only rises only in B: before (T0, shared) and after (B_60)
    let b = row(&d, 4);
    assert_eq!(
        (s(b, "condition"), s(b, "direction"), f(b, "n_points")),
        ("B", "rising", 2.0)
    );
    assert_eq!(b.get("few_points").unwrap().bool(), Some(true));
    assert!(b.get("fit").unwrap().is_null() && b.get("rho").unwrap().is_null());
    // the replicates of a point are counted
    let by = &b.get("by_condition").unwrap().arr()[0];
    let n: Vec<f64> = by
        .get("n")
        .unwrap()
        .arr()
        .iter()
        .filter_map(Value::f64)
        .collect();
    assert_eq!(n, [1.0, 2.0, 1.0, 1.0, 1.0]);
}

#[test]
fn weights_and_levels_change_the_priority_and_are_printed() {
    let lv = br#"{"format":"annot/1","rows":[{"id":"3","level":"2a","why":"x"},{"id":"4","level":"5","why":"y"}]}"#;
    let d = run(
        &[
            ("w_trend".into(), num(0.0)),
            ("w_intensity".into(), num(0.0)),
            ("w_level".into(), num(1.0)),
        ],
        Some(lv),
    );
    let ids: Vec<&str> = (0..ROWS.len()).map(|i| s(row(&d, i), "id")).collect();
    let by_level = (0..ROWS.len())
        .find(|&i| s(row(&d, i), "id") == "3")
        .unwrap();
    assert_eq!(f(row(&d, by_level), "rank"), 1.0, "{ids:?}");
    assert_eq!(s(row(&d, by_level), "level"), "2a");
    assert_eq!(f(row(&d, by_level), "priority"), 0.75);
    let p = d.get("params").unwrap();
    assert_eq!((f(p, "w_trend"), f(p, "w_level")), (0.0, 1.0));
    let keys: Vec<&str> = d
        .get("choices")
        .unwrap()
        .arr()
        .iter()
        .map(|c| s(c, "key"))
        .collect();
    assert!(!keys.contains(&"weights") && keys.contains(&"min_fit") && keys.contains(&"priority"));
}

#[test]
fn bad_inputs_are_errors_and_the_text_is_stable() {
    let (table, samples) = inputs();
    let e = trend_text(
        &[("min_fit".into(), num(1.0))],
        "t.mzfeat",
        &table,
        Some(&samples),
        None,
    )
    .unwrap_err();
    assert_eq!(e.key, "err.compare.param");
    let e = trend_text(
        &[],
        "t.mzfeat",
        &table,
        Some(&samples),
        Some(b"{\"format\":\"compare/1\"}"),
    )
    .unwrap_err();
    assert_eq!(e.key, "err.compare.input");
    let one: Vec<Sample> = vec![Sample::new("T0", "", 1)];
    let e = trend_text(
        &[],
        "t.mzfeat",
        &table,
        Some(to_json(&one).as_bytes()),
        None,
    );
    assert!(e.is_err());
    let a = trend_text(&[], "t.mzfeat", &table, Some(&samples), None).unwrap();
    assert_eq!(
        a,
        trend_text(&[], "t.mzfeat", &table, Some(&samples), None).unwrap()
    );
}
