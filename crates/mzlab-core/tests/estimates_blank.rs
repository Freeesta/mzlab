//! The blank level per m/z band (`estimates_blank::route`): synthetic `estimates/1` bodies with a noisy low band in the blanks.
use mzlab_core::json::{self, Value};
use serde_json::json;

fn file(name: &str, rows: serde_json::Value) -> serde_json::Value {
    json!({"schema":"estimates/1","file":name,"bands":{"width":50.0,"rows":rows}})
}

fn answer(body: serde_json::Value) -> Value {
    json::parse(
        mzlab_core::estimates_blank::route(&body.to_string())
            .unwrap()
            .as_bytes(),
    )
    .unwrap()
}

fn series() -> Vec<serde_json::Value> {
    vec![
        file(
            "Blank_1.mzML",
            json!([[0.0, 40, 9000.0], [50.0, 10, 1000.0], [100.0, 8, 1200.0]]),
        ),
        file(
            "Blank_2.mzML",
            json!([[0.0, 60, 11000.0], [50.0, 12, 1100.0], [100.0, 6, 1000.0]]),
        ),
        file(
            "Sample_t10.mzML",
            json!([[0.0, 90, 50000.0], [50.0, 70, 80000.0]]),
        ),
    ]
}

#[test]
fn the_noisy_low_band_stands_out_in_the_blank_files_only() {
    let v = answer(json!({"files": series(), "samples": null}));
    assert_eq!(v.get("roles").and_then(Value::str), Some("names"));
    assert_eq!(v.get("files").unwrap().arr().len(), 2);
    let bands = v.get("bands").unwrap().arr();
    assert_eq!(bands.len(), 3);
    let f = |i: usize, k: &str| bands[i].get(k).and_then(Value::f64).unwrap();
    assert_eq!(
        (
            f(0, "lo"),
            f(0, "hi"),
            f(0, "median"),
            f(0, "min"),
            f(0, "max")
        ),
        (0.0, 50.0, 10000.0, 9000.0, 11000.0)
    );
    assert_eq!((f(0, "files"), f(0, "features")), (2.0, 100.0));
    assert_eq!(f(1, "median"), 1050.0);
    // 10000 against the typical band (1200 is the median of 10000, 1050, 1100): the low band is far above it
    assert!(f(0, "vs_typical") > 5.0 && f(1, "vs_typical") < 1.0);
}

#[test]
fn roles_from_a_samples_file_win_over_the_names() {
    // the roles are swapped on a document the engine itself writes
    let names = ["Blank_1.mzML", "Blank_2.mzML", "Sample_t10.mzML"];
    let files: Vec<(String, String, String)> = names
        .iter()
        .map(|n| (n.to_string(), String::new(), String::new()))
        .collect();
    let mut list = mzlab_core::samples::propose(&files);
    list[0].kind = "sample".into();
    list[1].kind = "sample".into();
    list[2].kind = "blank".into();
    let samples: serde_json::Value =
        serde_json::from_str(&mzlab_core::samples::to_json(&list)).unwrap();
    let v = answer(json!({"files": series(), "samples": samples}));
    assert_eq!(v.get("roles").and_then(Value::str), Some("samples"));
    let names: Vec<&str> = v
        .get("files")
        .unwrap()
        .arr()
        .iter()
        .filter_map(Value::str)
        .collect();
    assert_eq!(names, ["Sample_t10.mzML"]);
}

#[test]
fn no_blank_gives_no_bands_and_says_so() {
    let v = answer(json!({"files": [series()[2].clone()], "samples": null}));
    assert!(v.get("bands").unwrap().arr().is_empty());
    assert_eq!(v.get("choices").unwrap().arr().len(), 2);
    assert_eq!(v.get("width").and_then(Value::f64), Some(50.0));
    assert!(mzlab_core::estimates_blank::route("{}").is_err());
}
