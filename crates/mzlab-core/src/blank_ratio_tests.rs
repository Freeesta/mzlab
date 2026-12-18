use super::*;
use crate::baseline::Baseline;

fn tri(h: f64) -> (Vec<f64>, Vec<f64>) {
    let rt: Vec<f64> = (0..=20).map(|i| i as f64 * 0.1).collect();
    let y = rt
        .iter()
        .map(|t| (h * (1.0 - (t - 1.0).abs())).max(0.0))
        .collect();
    (rt, y)
}

fn j(s: &str) -> serde_json::Value {
    serde_json::from_str(s).unwrap()
}

#[test]
fn ratio_is_sample_over_blank_on_the_same_bounds() {
    let (rt, ys) = tri(1000.0);
    let (_, yb) = tri(100.0);
    let (_, yb2) = tri(500.0);
    let s = Named {
        name: "S",
        rt: &rt,
        y: &ys,
    };
    let b = [
        Named {
            name: "B1",
            rt: &rt,
            y: &yb,
        },
        Named {
            name: "B2",
            rt: &rt,
            y: &yb2,
        },
    ];
    let v = j(&blank_ratio_json(&s, &b, 0.0, 2.0, Baseline::Zero).unwrap());
    assert!((v["blanks"][0]["ratio"].as_f64().unwrap() - 10.0).abs() < 1e-9);
    assert!((v["blanks"][1]["ratio"].as_f64().unwrap() - 2.0).abs() < 1e-9);
    assert!((v["sample"]["area"].as_f64().unwrap() - 60000.0).abs() < 1e-6);
}

#[test]
fn a_blank_that_cannot_divide_says_why() {
    let (rt, ys) = tri(1000.0);
    let zero = vec![0.0; rt.len()];
    let bad = vec![f64::NAN; rt.len()];
    let s = Named {
        name: "S",
        rt: &rt,
        y: &ys,
    };
    let b = [
        Named {
            name: "zero",
            rt: &rt,
            y: &zero,
        },
        Named {
            name: "bad",
            rt: &rt,
            y: &bad,
        },
        Named {
            name: "none",
            rt: &[],
            y: &[],
        },
    ];
    let v = j(&blank_ratio_json(&s, &b, 0.0, 2.0, Baseline::Zero).unwrap());
    for (i, why) in [
        "blank area is zero or below",
        "blank invalid",
        "blank empty",
    ]
    .iter()
    .enumerate()
    {
        assert!(v["blanks"][i].get("ratio").is_none());
        assert_eq!(v["blanks"][i]["reason"], *why);
    }
}

#[test]
fn edges_and_bad_bounds_give_nothing_and_a_quote_in_a_name_is_escaped() {
    let (rt, ys) = tri(10.0);
    let s = Named {
        name: "S\"x",
        rt: &rt,
        y: &ys,
    };
    assert!(blank_ratio_json(&s, &[], 0.0, 2.0, Baseline::Edges).is_none());
    assert!(blank_ratio_json(&s, &[], f64::NAN, 2.0, Baseline::Zero).is_none());
    let v = j(&blank_ratio_json(&s, &[], 0.0, 2.0, Baseline::Zero).unwrap());
    assert_eq!(v["sample"]["name"], "S\"x");
}
