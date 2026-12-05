//! The RT reference of the integrations table: the shift each sample's reference channel gives, the windows moved by it and the last column.

use super::*;
use crate::manint::table_text;

/// A channel of Q1 `q1` with a Gaussian peak at `apex` (min) over a small deterministic ripple, 0.01 min per point from 0 to 8 min.
fn channel(q1: f64, apex: f64) -> String {
    let (mut t, mut y) = (Vec::new(), Vec::new());
    for i in 0..800 {
        let x = i as f64 * 0.01;
        t.push(format!("{x:.2}"));
        let ripple = ((i * 7919) % 13) as f64;
        y.push(format!(
            "{:.1}",
            100.0 + ripple + 5000.0 * (-((x - apex) / 0.06).powi(2)).exp()
        ));
    }
    format!(
        "{{\"q1\":{q1},\"rt\":[{}],\"y\":[{}]}}",
        t.join(","),
        y.join(",")
    )
}

/// Two samples: the second runs `drift` min late (reference at 5 + drift, target at 3 + drift).
fn files(drift: f64) -> String {
    let s = |n: &str, d: f64| {
        format!(
            "{{\"name\":\"{n}.mzML\",\"transitions\":[{},{}]}}",
            channel(200.1, 3.0 + d),
            channel(300.2, 5.0 + d)
        )
    };
    format!("[{},{}]", s("a", 0.0), s("b", drift))
}

const WINDOWS: &str = r#"[{"file":0,"tr":0,"a":2.8,"b":3.2},{"file":1,"tr":0,"a":2.8,"b":3.2,"baseline":"line","line":[2.8,100,3.2,100],"noise":[1,2]}]"#;

#[test]
fn each_sample_moves_its_windows_by_its_reference_shift() {
    let f = files(0.3);
    let ev = evidence_text(&f, "300.2@5").unwrap();
    assert!(ev.contains("\"sample_id\":0,\"file\":\"a.mzML\",\"channel\":300.2,\"match_da\":0.5,\"rt_shift_min\":0,"), "{ev}");
    assert!(ev.contains("\"sample_id\":1,\"file\":\"b.mzML\",\"channel\":300.2,\"match_da\":0.5,\"rt_shift_min\":0.3,"), "{ev}");
    let w = windows_text(WINDOWS, &ev).unwrap();
    assert_eq!(
        w,
        r#"[{"file":0,"tr":0,"a":2.8,"b":3.2},{"file":1,"tr":0,"a":3.1,"b":3.5,"baseline":"line","line":[3.1,100,3.5,100],"noise":[1.3,2.3]}]"#
    );
    let csv = column_text(&table_text(&f, &w, true).unwrap(), &ev).unwrap();
    let head: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    assert_eq!(head.last(), Some(&"rt_shift_min"));
    let rows: Vec<Vec<&str>> = csv
        .lines()
        .skip(1)
        .map(|l| l.split(',').collect())
        .collect();
    // both apexes found inside their windows, the second sample's row says its shift, the sum row none
    assert_eq!(rows[0][4], "3.000");
    assert_eq!(rows[1][4], "3.300");
    assert_eq!(rows[0].last(), Some(&"0"));
    assert_eq!(rows[1].last(), Some(&"0.3"));
    assert_eq!(rows[2][1], "sum");
    assert_eq!(rows[2].last(), Some(&""));
}

#[test]
fn the_object_shape_keeps_its_keys_and_an_unmoved_sample_keeps_its_window() {
    let ev = evidence_text(&files(0.0), "300.2@5").unwrap();
    let doc = r#"{"windows":[{"file":0,"tr":0,"a":2.8,"b":3.2}],"columns":["state"]}"#;
    assert_eq!(windows_text(doc, &ev).unwrap(), doc);
}

#[test]
fn a_sample_without_the_channel_or_a_search_too_narrow_moves_nothing() {
    let f = files(0.3);
    let ev = evidence_text(&f, "400@5").unwrap();
    assert!(ev.contains("\"channel\":null"), "{ev}");
    assert!(ev.contains("\"status\":\"not_found\""), "{ev}");
    assert_eq!(windows_text(WINDOWS, &ev).unwrap(), WINDOWS);
    let narrow = evidence_text(&f, "300.2@4:0.1").unwrap();
    assert!(!narrow.contains("\"status\":\"ok\""), "{narrow}");
}

#[test]
fn a_bad_spec_is_refused_by_its_key() {
    assert_eq!(
        evidence_text(&files(0.0), "300.2").unwrap_err().key,
        "err.rt.ref.spec"
    );
    assert_eq!(
        evidence_text(&files(0.0), "300.2@5:9").unwrap_err().key,
        "err.rt.ref.span"
    );
}

#[test]
fn a_quoted_label_does_not_move_the_sample_cell() {
    assert_eq!(field(r#"x,"a,b",3,"#, 2), "3");
    assert_eq!(field("x,y", 5), "");
}
