//! `quant.kinetics@1` with `products`: a synthetic parent (k1 0.04 and 0.02 per minute in two series) and a product that forms from it and decays
//! (k2 0.012 and 0.008); the fit gives k2 back, and the default document has none of the new keys.

use super::kinetics::kinetics_text;
use mzlab_core::json::{parse, Value};

const TIMES: [f64; 8] = [2.0, 5.0, 10.0, 20.0, 30.0, 45.0, 60.0, 90.0];
const SERIES: [(&str, f64, f64); 2] = [("Fe", 0.04, 0.012), ("Cu", 0.02, 0.008)];

fn inputs() -> (String, Vec<u8>) {
    let mut a = "file,id,area\n".to_string();
    let mut files = Vec::new();
    for (c, k1, k2) in SERIES {
        for t in TIMES {
            let n = format!("{c}_t{}.mzML", t as i64);
            let prod = 1.0e6 * k1 / (k2 - k1) * ((-k1 * t).exp() - (-k2 * t).exp());
            a += &format!("{n},parent,{}\n{n},prod,{prod}\n", 1.0e6 * (-k1 * t).exp());
            files.push((n, String::new(), String::new()));
        }
    }
    (
        a,
        mzlab_core::samples::to_json(&mzlab_core::samples::propose(&files)).into_bytes(),
    )
}

fn run(p: &str) -> Result<Value, String> {
    let (a, s) = inputs();
    let params = match parse(p.as_bytes()).unwrap() {
        Value::Obj(o) => o,
        _ => unreachable!(),
    };
    let r = kinetics_text(&params, a.as_bytes(), &s, b"").map_err(|e| e.key.to_string())?;
    Ok(parse(r.0.as_bytes()).unwrap())
}

fn fit<'a>(doc: &'a Value, id: &str, series: &str) -> &'a Value {
    doc.get("fits")
        .unwrap()
        .arr()
        .iter()
        .find(|f| {
            f.get("id").unwrap().str() == Some(id) && f.get("series").unwrap().str() == Some(series)
        })
        .unwrap()
}

#[test]
fn k2_is_fitted_from_the_parent_k_of_the_same_series() {
    let doc = run(r#"{"products":"prod","parent":"parent","use_t0":false}"#).unwrap();
    for (c, k1, k2) in SERIES {
        let f = fit(&doc, "prod", c);
        assert_eq!(f.get("model").unwrap().str(), Some("formation_decay"));
        assert_eq!(f.get("k1_source").unwrap().str(), Some("parent:parent"));
        let got = f.get("k2").unwrap().f64().unwrap();
        assert!((got - k2).abs() / k2 < 0.03, "{c} k2 {got}");
        assert!((f.get("k1").unwrap().f64().unwrap() - k1).abs() / k1 < 0.02);
        let ci = f.get("k2_ci").unwrap().arr();
        assert!(ci[0].f64().unwrap() <= got && got <= ci[1].f64().unwrap());
        assert!(fit(&doc, "parent", c).get("model").is_none());
    }
    let logged = doc
        .get("choices")
        .unwrap()
        .arr()
        .iter()
        .filter(|c| c.get("key").unwrap().str() == Some("model"))
        .count();
    assert_eq!(logged, 2);
}

#[test]
fn a_given_k1_replaces_the_parent_and_ids_do_not_hide_the_parent() {
    let doc = run(r#"{"ids":"prod","products":"prod","k1":0.04,"use_t0":false}"#).unwrap();
    let f = fit(&doc, "prod", "Fe");
    assert_eq!(f.get("k1_source").unwrap().str(), Some("given"));
    assert!((f.get("k2").unwrap().f64().unwrap() - 0.012).abs() < 0.0005);
    let doc = run(r#"{"ids":"prod","products":"prod","parent":"parent","use_t0":false}"#).unwrap();
    assert!(fit(&doc, "prod", "Cu").get("k2").is_some());
}

#[test]
fn the_default_document_has_no_formation_keys_and_bad_settings_are_param_errors() {
    let doc = run("{}").unwrap();
    assert!(doc.get("params").unwrap().get("products").is_none());
    assert!(doc
        .get("fits")
        .unwrap()
        .arr()
        .iter()
        .all(|f| f.get("model").is_none()));
    assert_eq!(
        run(r#"{"products":"prod"}"#).unwrap_err(),
        "err.flow.kinetics.param"
    );
    assert_eq!(
        run(r#"{"products":"prod","parent":"prod"}"#).unwrap_err(),
        "err.flow.kinetics.param"
    );
    let doc = run(r#"{"products":"prod","parent":"ghost","use_t0":false}"#).unwrap();
    assert_eq!(
        fit(&doc, "prod", "Fe").get("error").unwrap().str(),
        Some("no_parent_k")
    );
}
