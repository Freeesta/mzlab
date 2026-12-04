//! The blank bands of `estimate`: roles from a `--samples` file or from the names, the `blank` member of `estimate/1`, the table and the exit codes.

use mzlab_core::json::{self, Value};

use crate::execute;
use crate::flow_run_tests::{fixture, p};

fn run(args: &[&str]) -> crate::Outcome {
    let mut a = vec!["estimate".to_string()];
    a.extend(args.iter().map(|x| x.to_string()));
    execute(&a)
}

fn data(d: &std::path::Path) -> Vec<String> {
    ["s_t000", "s_t010", "s_t030"]
        .iter()
        .map(|k| p(&d.join("data").join(format!("{k}.mzML"))).to_string())
        .collect()
}

#[test]
fn a_samples_file_names_the_blank_and_the_bands_come_from_it() {
    let (d, _) = fixture("estimate_blank");
    let files = data(&d);
    let names: Vec<(String, String, String)> = files
        .iter()
        .map(|f| {
            (
                f.rsplit('/').next().unwrap().to_string(),
                String::new(),
                String::new(),
            )
        })
        .collect();
    let mut list = mzlab_core::samples::propose(&names);
    for (i, s) in list.iter_mut().enumerate() {
        s.kind = if i == 0 { "blank" } else { "sample" }.into();
    }
    let sf = d.join("samples.json");
    std::fs::write(&sf, mzlab_core::samples::to_json(&list)).unwrap();
    let mut args: Vec<&str> = files.iter().map(String::as_str).collect();
    args.extend(["--axis", "da", "--samples", p(&sf), "--json"]);
    let o = run(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = json::parse(&o.stdout).unwrap();
    let b = v.get("blank").expect("blank member");
    assert_eq!(b.get("roles").and_then(Value::str), Some("samples"));
    assert_eq!(b.get("files").unwrap().arr().len(), 1);
    assert!(!b.get("bands").unwrap().arr().is_empty());
    assert_eq!(b.get("width").and_then(Value::f64), Some(50.0));
    // the table says it is evidence
    let mut t: Vec<&str> = files.iter().map(String::as_str).collect();
    t.extend(["--axis", "da", "--samples", p(&sf)]);
    assert!(String::from_utf8_lossy(&run(&t).stdout).contains("blank level per m/z band"));
    // a samples file that is missing is exit 4, one that is not a samples document exit 2
    let mut bad: Vec<&str> = files.iter().map(String::as_str).collect();
    bad.extend(["--samples", "/no/such/samples.json"]);
    assert_eq!(run(&bad).code, 4);
    std::fs::write(&sf, "{}").unwrap();
    let mut bad: Vec<&str> = files.iter().map(String::as_str).collect();
    bad.extend(["--samples", p(&sf)]);
    assert_eq!(run(&bad).code, 2);
}

#[test]
fn without_a_samples_file_the_names_decide_and_no_blank_gives_no_bands() {
    let (d, _) = fixture("estimate_blank_names");
    let files = data(&d);
    let mut args: Vec<&str> = files.iter().map(String::as_str).collect();
    args.extend(["--axis", "da", "--json"]);
    let v = json::parse(&run(&args).stdout).unwrap();
    let b = v.get("blank").unwrap();
    assert_eq!(b.get("roles").and_then(Value::str), Some("names"));
    assert!(b.get("files").unwrap().arr().is_empty() && b.get("bands").unwrap().arr().is_empty());
}

#[test]
fn the_band_width_is_an_option_and_a_bad_one_is_a_usage_error() {
    let (d, _) = fixture("estimate_blank_width");
    let files = data(&d);
    let mut args: Vec<&str> = files.iter().map(String::as_str).collect();
    args.extend(["--axis", "da", "--band-width", "20", "--json"]);
    let v = json::parse(&run(&args).stdout).unwrap();
    assert_eq!(
        v.get("blank").unwrap().get("width").and_then(Value::f64),
        Some(20.0)
    );
    assert_eq!(
        v.get("files").unwrap().arr()[0]
            .get("bands")
            .unwrap()
            .get("width")
            .and_then(Value::f64),
        Some(20.0)
    );
    for bad in ["0", "abc", "5000"] {
        let mut a: Vec<&str> = files.iter().map(String::as_str).collect();
        a.extend(["--band-width", bad]);
        assert_eq!(run(&a).code, 2, "{bad}");
    }
}
