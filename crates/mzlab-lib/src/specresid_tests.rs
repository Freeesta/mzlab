use super::*;

/// A side as the callers send it: the `rebin=` answer of the route with the bins and intensities given (m/z = the bin).
fn side(name: &str, precursor: f64, bins: &[(f64, f64)]) -> String {
    let col = |f: &dyn Fn(&(f64, f64)) -> f64| {
        bins.iter()
            .map(|b| f(b).to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{\"name\":\"{name}\",\"precursor\":{precursor},\"ce_values\":[20],\"spectrum\":{{\"mode\":\"bins\",\"rule\":\"nominal\",\"bin\":[{b}],\"mz\":[{b}],\"y\":[{}]}}}}",
        col(&|b| b.1),
        b = col(&|b| b.0)
    )
}

fn run(params: &str, a: String, b: String) -> Value {
    let t = residual_text(params, &format!("{{\"a\":{a},\"b\":{b}}}")).unwrap();
    parse(t.as_bytes()).unwrap()
}

fn classes(v: &Value) -> Vec<(f64, String, f64)> {
    v.get("peaks")
        .map(Value::arr)
        .unwrap()
        .iter()
        .map(|p| {
            (
                p.get("bin").and_then(Value::f64).unwrap(),
                p.get("class").and_then(Value::str).unwrap().to_string(),
                p.get("left").and_then(Value::f64).unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_one_to_one_mix_keeps_the_other_compound_and_the_excess_of_the_shared_fragment() {
    // reference: 80 (50), 120 (100); other compound: 95 (60), 120 (200); the mix sums them
    let r = side("ref", 200.1, &[(80.0, 50.0), (120.0, 100.0)]);
    let a = side("mix", 200.1, &[(80.0, 50.0), (95.0, 60.0), (120.0, 300.0)]);
    let v = run("", a, r);
    let c = classes(&v);
    assert_eq!(c[0], (80.0, "explained".into(), 0.0));
    assert_eq!(c[1], (95.0, "left".into(), 60.0));
    // the fit takes 80 alone (120 is three times the reference): scale 1, and 120 keeps its excess
    let s = v.get("scale").unwrap();
    assert_eq!(s.get("value").and_then(Value::f64), Some(1.0));
    assert_eq!(s.get("pairs_used").and_then(Value::f64), Some(1.0));
    assert_eq!(c[2], (120.0, "shared".into(), 200.0));
    assert_eq!(v.get("left_fraction").and_then(Value::f64), Some(0.634146));
    assert_eq!(v.get("search_offered").and_then(Value::bool), Some(true));
}

#[test]
fn a_parent_explains_a_product_through_the_shifted_fragments() {
    // the product carries +16 on the precursor and on the fragment that keeps it; the neutral fragment stays where it is
    let parent = side("parent", 300.0, &[(150.0, 100.0), (200.0, 40.0)]);
    let product = side("product", 316.0, &[(150.0, 100.0), (216.0, 40.0)]);
    let v = run("", product, parent);
    assert_eq!(
        v.get("shift")
            .and_then(|s| s.get("da"))
            .and_then(Value::f64),
        Some(16.0)
    );
    let pk = v.get("peaks").map(Value::arr).unwrap();
    assert_eq!(pk[1].get("pair").and_then(Value::str), Some("shifted"));
    assert!(classes(&v).iter().all(|c| c.1 == "explained"));
    assert_eq!(v.get("left_fraction").and_then(Value::f64), Some(0.0));
    assert_eq!(v.get("search_offered").and_then(Value::bool), Some(false));
}

#[test]
fn a_pure_spectrum_leaves_nothing_and_a_given_scale_is_kept() {
    let r = side("ref", 200.1, &[(80.0, 10.0), (120.0, 20.0)]);
    let a = side("pure", 200.1, &[(80.0, 30.0), (120.0, 60.0)]);
    let v = run("", a.clone(), r.clone());
    let s = v.get("scale").unwrap();
    assert_eq!(s.get("value").and_then(Value::f64), Some(3.0));
    assert_eq!(s.get("source").and_then(Value::str), Some("fitted"));
    assert_eq!(v.get("left_total").and_then(Value::f64), Some(0.0));
    let v = run("{\"scale\":1}", a, r);
    let s = v.get("scale").unwrap();
    assert_eq!(s.get("source").and_then(Value::str), Some("given"));
    // with the scale held at 1 each peak is three times the reference: 20 and 40 left
    assert_eq!(v.get("left_total").and_then(Value::f64), Some(60.0));
}

#[test]
fn unknown_or_bad_parameters_are_refused() {
    let r = || side("r", 1.0, &[(80.0, 1.0)]);
    for (p, key) in [
        ("{\"nope\":1}", "err.spectrum.residual.param"),
        ("{\"shared_ratio\":0.5}", "err.spectrum.residual.value"),
        ("{\"min_left\":2}", "err.spectrum.residual.value"),
    ] {
        let e = residual_text(p, &format!("{{\"a\":{},\"b\":{}}}", r(), r())).unwrap_err();
        assert_eq!(e.key, key, "{p}");
    }
}
