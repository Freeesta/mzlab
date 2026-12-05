//! Tests of the opt-in RT map of `pair` (`rt_warp`) on synthetic tables: nine species (invented neutral masses) whose negative RT is the positive
//! one stretched and delayed (1.02 t + 0.3 min), and a decoy at the mass of species 5 that sits 0.05 min from its positive ion on the raw axes.

use super::*;
use mzlab_core::json::{parse, Value};

const H: f64 = 1.007276;

fn mass(k: usize) -> f64 {
    150.05 + 20.1 * k as f64
}

fn tables() -> (String, String) {
    let (mut pos, mut neg) = (String::from("id,mz,rt\n"), String::from("id,mz,rt\n"));
    for k in 1..=9 {
        let t = k as f64;
        pos += &format!("P{k},{:.5},{t:.2}\n", mass(k) + H);
        neg += &format!("N{k},{:.5},{:.2}\n", mass(k) - H, 1.02 * t + 0.3);
    }
    neg += &format!("D5,{:.5},5.05\n", mass(5) - H);
    (pos, neg)
}

fn go(params: &str) -> Result<Value> {
    let (pos, neg) = tables();
    let req = format!(
        "{{\"pos\":{{\"name\":\"p.csv\",\"text\":{}}},\"neg\":{{\"name\":\"n.csv\",\"text\":{}}},\"params\":{params}}}",
        mzlab_core::jsonb::write(&mzlab_core::jsonb::text(&pos)),
        mzlab_core::jsonb::write(&mzlab_core::jsonb::text(&neg))
    );
    route(&req).map(|d| parse(d.as_bytes()).unwrap())
}

fn got(d: &Value) -> Vec<(String, String)> {
    d.get("pairs")
        .unwrap()
        .arr()
        .iter()
        .map(|p| {
            let s = |k: &str| p.get(k).unwrap().str().unwrap().to_string();
            (s("pos"), s("neg"))
        })
        .collect()
}

fn choice<'a>(d: &'a Value, what: &str) -> Option<&'a Value> {
    d.get("choices")
        .unwrap()
        .arr()
        .iter()
        .find(|c| c.get("what").and_then(Value::str) == Some(what))
}

#[test]
fn without_the_map_only_the_decoy_pairs() {
    let d = go("{}").unwrap();
    assert_eq!(got(&d), [("P5".to_string(), "D5".to_string())]);
    // the default bytes hold no key of the map
    let text = mzlab_core::jsonb::write(&d);
    assert!(
        !text.contains("rt_warp") && !text.contains("rt_neg_mapped") && !text.contains("rt_gap")
    );
}

#[test]
fn with_the_map_every_species_pairs_and_the_decoy_does_not() {
    let d = go(r#"{"rt_warp":"piecewise"}"#).unwrap();
    let want: Vec<(String, String)> = (1..=9)
        .map(|k| (format!("P{k}"), format!("N{k}")))
        .collect();
    assert_eq!(got(&d), want);
    let w = choice(&d, "rt_warp").expect("the map is logged");
    // anchors: eight true species and the decoy (the nearest of P5 on the raw axes); N5 is not one
    let anchors = w.get("anchors").unwrap().arr();
    assert_eq!(anchors.len(), 9);
    assert!(anchors
        .iter()
        .any(|a| a.get("neg").and_then(Value::str) == Some("D5")));
    assert!(anchors
        .iter()
        .all(|a| a.get("neg").and_then(Value::str) != Some("N5")));
    assert_eq!(w.get("nodes").unwrap().arr().len(), 3);
    let unmatched = d.get("unmatched").unwrap().get("neg").unwrap().arr();
    assert_eq!(unmatched.len(), 1);
    let p = d.get("params").unwrap();
    assert_eq!(p.get("rt_warp").and_then(Value::str), Some("piecewise"));
    assert_eq!(p.get("rt_gap").and_then(Value::f64), Some(0.5));
    // the mapped RT is in every pair and is the one drt uses
    for x in d.get("pairs").unwrap().arr() {
        let f = |k: &str| x.get(k).unwrap().f64().unwrap();
        assert!((f("rt_neg_mapped") - f("rt_pos") - f("drt")).abs() < 1e-3);
        assert!(f("drt").abs() <= 0.1);
    }
    let csv = d.get("csv").unwrap().str().unwrap();
    assert!(csv
        .lines()
        .next()
        .unwrap()
        .ends_with(",mutual,rt_neg_mapped"));
    assert!(csv.lines().all(|l| l.matches(',').count() == 10), "{csv}");
}

#[test]
fn too_few_anchors_skip_the_map_and_say_so() {
    // rt_gap below every true shift: only the decoy is an anchor
    let d = go(r#"{"rt_warp":"piecewise","rt_gap":0.1}"#).unwrap();
    assert!(choice(&d, "rt_warp").is_none());
    let s = choice(&d, "rt_warp_skipped").expect("the skip is logged");
    assert_eq!(s.get("n_anchors").and_then(Value::f64), Some(1.0));
    assert_eq!(got(&d), [("P5".to_string(), "D5".to_string())]);
}

#[test]
fn a_bad_map_value_is_refused() {
    for p in [
        r#"{"rt_warp":"linear"}"#,
        r#"{"rt_gap":0}"#,
        r#"{"rt_gap":9}"#,
    ] {
        assert_eq!(go(p).unwrap_err().key, "err.pair.param", "{p}");
    }
}
