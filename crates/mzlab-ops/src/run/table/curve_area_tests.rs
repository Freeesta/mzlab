//! `area=auto` of `quant.curve@1` (MANINT-VS-AUTO): the line is fitted on the `auto_area` column of `peak table --columns auto`, so two runs show
//! how the slope and the concentrations move; a row the engine made keeps its own area; the default and every other byte stay as they were.

use super::tests::{exact, run};
use super::*;

/// The responses of `exact` with an `origin` and an `auto_area` 10 % above each manual area (a row of the engine's own: `auto`, no auto_area).
fn with_auto() -> (String, String) {
    let (r, s) = exact();
    let mut out = String::from("sample,name,area,height,snr,origin,auto_area\n");
    for l in r.lines().skip(1) {
        let a: f64 = l.split(',').nth(2).unwrap().parse().unwrap();
        out += &if l.starts_with("u2,") {
            format!("{l},auto,\n")
        } else {
            format!("{l},manual,{}\n", a * 1.1)
        };
    }
    (out, s)
}

fn slope(doc: &Value) -> f64 {
    doc.get("curves")
        .unwrap()
        .at(0)
        .unwrap()
        .get("b")
        .and_then(Value::f64)
        .unwrap()
}

#[test]
fn the_automatic_area_moves_the_line_and_the_default_does_not() {
    let (r, s) = with_auto();
    let (plain, _, _) = run(&[], &exact().0, &s);
    let (manual, csv_m, _) = run(&[], &r, &s);
    let (auto, csv_a, _) = run(&[("area", "auto")], &r, &s);
    assert_eq!(slope(&plain), slope(&manual));
    assert!(
        (slope(&auto) / slope(&manual) - 1.1).abs() < 1e-9,
        "{} {}",
        slope(&auto),
        slope(&manual)
    );
    assert_eq!(auto.get("area").and_then(Value::str), Some("auto"));
    assert!(manual.get("area").is_none());
    assert_ne!(csv_m, csv_a);
    // u2 is an engine row: its own area, the same in both runs
    let resp = |csv: &str| {
        csv.lines()
            .find(|l| l.starts_with("A,u2,"))
            .unwrap()
            .split(',')
            .nth(6)
            .unwrap()
            .to_string()
    };
    assert_eq!(resp(&csv_m), resp(&csv_a));
}

#[test]
fn auto_needs_its_column_and_the_area_signal() {
    let (r, s) = exact();
    let p = |kv: &[(&str, &str)]| {
        kv.iter()
            .map(|(k, v)| (k.to_string(), Value::Str(v.to_string())))
            .collect::<Vec<_>>()
    };
    let err = |kv: &[(&str, &str)], resp: &str| {
        curve_text(&p(kv), resp.as_bytes(), s.as_bytes())
            .unwrap_err()
            .key
    };
    assert_eq!(err(&[("area", "auto")], &r), "err.flow.curve.responses");
    let (ra, _) = with_auto();
    assert_eq!(
        err(&[("area", "auto"), ("signal", "height")], &ra),
        "err.flow.curve.param"
    );
    assert_eq!(err(&[("area", "both")], &ra), "err.flow.curve.param");
}
