//! The spectrum preparation of the composition search (`comprep`) gives, from the raw profile and the parameters, the answer the engine
//! gave on the numbers the panel's old JavaScript prepared (`tools/comp_prep_golden.js`, `tests/golden/ref/composition_prep.json`).

use std::path::Path;

use mzlab_core::comproute::{composition_route, composition_try};
use mzlab_core::routes::Query;
use serde_json::Value;

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b == b'.' {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn golden() -> Value {
    serde_json::from_slice(
        &std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/golden/ref/composition_prep.json"),
        )
        .unwrap(),
    )
    .unwrap()
}

fn raw_query(g: &Value, c: &Value) -> String {
    let p = &c["params"];
    let mut q = format!(
        "{}&spec={}&cent={}&sn={}&minfit={}",
        g["base"].as_str().unwrap(),
        enc(g["spec"].as_str().unwrap()),
        p["cent"].as_str().unwrap(),
        p["sn"],
        p["minfit"]
    );
    if !c["ms2"].as_str().unwrap().is_empty() {
        q += &format!("&ms2={}", enc(c["ms2"].as_str().unwrap()));
    }
    let old = c["old_query"].as_str().unwrap();
    // the score parameters the page maps from its settings travel unchanged
    for k in [
        "r200", "sppm", "sint", "isotol", "imin", "inoise", "fppm", "norm", "w",
    ] {
        if let Some(kv) = old.split('&').find(|x| x.starts_with(&format!("{k}="))) {
            q += &format!("&{kv}");
        }
    }
    q
}

#[test]
fn the_engine_prepares_the_spectrum_like_the_old_javascript() {
    let g = golden();
    for c in g["cases"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let got: Value =
            serde_json::from_str(&composition_route(&Query::parse(&raw_query(&g, c))).unwrap())
                .unwrap();
        let old_text = composition_route(&Query::parse(c["old_query"].as_str().unwrap())).unwrap();
        let mut want: Value = serde_json::from_str(&old_text).unwrap();
        let minfit = c["params"]["minfit"].as_f64().unwrap();
        let before = want["results"].as_array().unwrap().len();
        if minfit > 0.0 {
            want["results"].as_array_mut().unwrap().retain(|r| {
                r["score"].is_null() || r["score"]["total"].as_f64().unwrap() * 100.0 >= minfit
            });
        }
        let prep = got.as_object().unwrap().get("prep").unwrap().clone();
        let mut got = got;
        got.as_object_mut().unwrap().remove("prep");
        // the engine counts what `minfit` dropped, at the top level of the answer, only when `minfit` is on
        let dropped = got.as_object_mut().unwrap().remove("n_dropped_minfit");
        let left = want["results"].as_array().unwrap().len();
        assert_eq!(
            dropped.map(|d| d.as_u64().unwrap() as usize),
            (minfit > 0.0).then_some(before - left),
            "{name}"
        );
        assert_eq!(
            got, want,
            "{name}: the list differs from the old JavaScript's"
        );
        assert_eq!(
            prep["n_kept"].as_u64().unwrap(),
            c["n_prepared"].as_u64().unwrap(),
            "{name}"
        );
        // M+1/M and M+2/M are measured on the prepared peaks; the 13C step is the engine's 1.003355 (the old 1.0033548 differs by 2e-7 Da)
        let o = &c["old_observed_prepared"];
        for k in ["m1", "m2"] {
            let (a, b) = (prep[k].as_f64().unwrap(), o[k].as_f64().unwrap());
            assert!((a - b).abs() < 1e-9, "{name} {k}: {a} against {b}");
        }
        eprintln!(
            "{name}: prepared {} {} (old on the raw profile: {} {}), {} of the old list dropped",
            prep["m1"],
            prep["m2"],
            c["old_observed_raw"]["m1"],
            c["old_observed_raw"]["m2"],
            before - left
        );
    }
}

#[test]
fn without_the_new_keys_the_answer_is_the_engines_and_a_bad_request_says_why() {
    let q = "mz=324.20704&elements=C%3A0-30%2CH%3A0-60%2CN%3A0-6%2CO%3A0-6&tol=5";
    let a = composition_route(&Query::parse(q)).unwrap();
    assert!(!a.contains("\"prep\""));
    for bad in [
        "mz=324.2&cent=weird",
        "mz=324.2&sn=abc",
        "mz=x",
        "mz=324.2&spec=1&minfit=z",
    ] {
        assert_eq!(
            composition_try(&Query::parse(bad)).unwrap_err().key,
            "err.comp.query",
            "{bad}"
        );
    }
}

#[test]
fn a_tolerance_and_the_isotope_check_are_parameters() {
    let g = golden();
    let c = &g["cases"][0];
    let base = raw_query(&g, c);
    let v = |extra: &str| -> Value {
        serde_json::from_str(&composition_route(&Query::parse(&format!("{base}{extra}"))).unwrap())
            .unwrap()
    };
    let plain = v("");
    assert!(
        plain["results"][0]["iso"].get("ok").is_none(),
        "no isotope check unless asked"
    );
    let on = v("&isoc=1");
    assert!(on["results"][0]["iso"]["ok"].is_boolean() && on["prep"]["iso_check"] == true);
    // a window too narrow to reach M+1 gives no ratio
    assert!(v("&otol=0.0000001")["prep"]["m1"].is_null());
}
