//! The shape gates of `tp.dig_lr` (`min_half`, `max_fwhm`, `max_asym`) on the demo full-scan files: a plan that sets them gives the page's
//! bytes (the site runs this executor as wasip1, the app natively), with the gates in the settings echo and the checks of each point; a gate out
//! of range is `err.peak.shapeGate` (exit 2) before a file is read.

use super::*;
use serde_json::Value;

const DIG: &str = r#",{"id":"dig","step":"tp.dig_lr@1","in":{"table":"gap.table","samples":"file:samples.json","parent":"file:parent.json","index":["idx.index"]},"params":{"min_half":4,"max_asym":3}}"#;

#[test]
fn a_plan_with_shape_gates_gives_the_bytes_of_the_page() {
    let d = fixture_with("dig_gates", None, &[]);
    run_flow(&d, DIG);
    let (_, dg, _) = page_dig(&d, r#"{"min_half": 4, "max_asym": 3}"#);
    let page = summary(&dg, "{}") + "\n";
    let got = std::fs::read_to_string(d.join("work/dig.json")).unwrap();
    assert!(
        got == page,
        "dig JSON differs: flow {} bytes, page {}",
        got.len(),
        page.len()
    );
    let v: Value = serde_json::from_str(&got).unwrap();
    assert_eq!(v["settings"]["min_half"], 4);
    assert_eq!(v["settings"]["max_fwhm"], 0.0);
    assert_eq!(v["settings"]["max_asym"], 3.0);
    let p = &v["rows"][0]["points"][0];
    assert!(p["shape_checks"].is_array(), "{p}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_gate_out_of_range_is_refused_with_its_key_and_exit_2() {
    let d = fixture_with("dig_gates_bad", None, &[]);
    let bad = DIG.replace(r#""max_asym":3"#, r#""max_asym":0.5"#);
    let (run, prov) =
        crate::flow::run_plan(plan(&bad).as_bytes(), &d, &d.join("work"), 2, None).unwrap();
    assert!(!d.join("work/dig.json").exists());
    assert!(prov.contains("err.peak.shapeGate"), "{prov}");
    assert_eq!(crate::exit::code_of_key("err.peak.shapeGate"), 2);
    let _ = std::fs::remove_dir_all(&d);
}

/// The Dig with the gates on, cut to its first 12 rows and without `merged` (the view reads neither the rest nor that list), is the golden file
/// the page's Dig view opens (`tests_e2e/e2e_flow_dig_view.py`); `MZLAB_UPDATE_GOLDEN=1` rewrites it.
#[test]
fn the_dig_with_gates_is_the_golden_file_of_the_page_view() {
    let d = fixture_with("dig_gates_golden", None, &[]);
    run_flow(&d, DIG);
    let mut v: Value =
        serde_json::from_str(&std::fs::read_to_string(d.join("work/dig.json")).unwrap()).unwrap();
    v["rows"].as_array_mut().unwrap().truncate(12);
    v["merged"] = Value::Array(vec![]);
    let got = serde_json::to_string(&v).unwrap() + "\n";
    let gold =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/dig/dig_gates.json");
    if std::env::var_os("MZLAB_UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(gold.parent().unwrap()).unwrap();
        std::fs::write(&gold, &got).unwrap();
    }
    assert!(
        got == std::fs::read_to_string(&gold).unwrap(),
        "MZLAB_UPDATE_GOLDEN=1 rewrites it"
    );
    let _ = std::fs::remove_dir_all(&d);
}
