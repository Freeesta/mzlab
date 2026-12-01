//! `table.kmd@1` in a plan: a `.mzfeat` written by the real store on invented rows (a CF2 homologous series and two loose ions) gives the same text as
//! the engine called by hand (`kmd_json`), the parameters reach the engine, and a second run writes the same bytes.

use std::path::Path;

use mzlab_feat::recipe::Recipe;
use mzlab_feat::stat::kmd_json;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_DETECTED};

const CF2: f64 = 49.996806;

/// (m/z, RT): five members of a CF2 series with growing RT, then two unrelated ions.
fn points() -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = (0..5)
        .map(|i| (263.0 + CF2 * i as f64, 4.0 + 0.8 * i as f64))
        .collect();
    v.push((301.1234, 3.1));
    v.push((412.3456, 9.2));
    v
}

fn table(pts: &[(f64, f64)]) -> Vec<u8> {
    let mut t = Aligned::with_capacity(1, pts.len());
    for (mz, rt) in pts {
        t.mz.push(*mz);
        t.rt.push(*rt);
        t.area.push(1.0e6);
        t.height.push(1.0e5);
        t.apex_rt.push(*rt as f32);
        t.width.push(0.1);
        t.state.push(CELL_DETECTED);
    }
    let origin = Origin {
        inputs: vec![("a.mzML".to_string(), String::new())],
        ..Origin::default()
    };
    write_table(&t, &Recipe::default(), &origin)
}

fn dir(tag: &str) -> std::path::PathBuf {
    dir_of(tag, &points())
}

fn dir_of(tag: &str, pts: &[(f64, f64)]) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_kmd_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    std::fs::write(d.join("table.mzfeat"), table(pts)).unwrap();
    d
}

fn run(d: &Path, params: &str) -> String {
    let plan = format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"table.mzfeat","type":"table"}}],"steps":[
        {{"id":"k","step":"table.kmd@1","in":{{"table":"file:table.mzfeat"}},"params":{params}}}]}}"#
    );
    let (run, prov) = crate::flow::run_plan(plan.as_bytes(), d, &d.join("work"), 1, None).unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    std::fs::read_to_string(d.join("work").join("k.json")).unwrap()
}

/// The engine called by hand on the same rows.
fn by_hand(extra: &str) -> String {
    let rows: Vec<String> = points()
        .iter()
        .map(|(mz, rt)| format!("{{\"mz\":{mz},\"rt\":{rt}}}"))
        .collect();
    let body = format!("{{\"features\":[{}]{extra}}}", rows.join(","));
    kmd_json(body.as_bytes()).unwrap()
}

#[test]
fn the_plan_gives_the_engine_text_and_the_same_bytes_twice() {
    let d = dir("default");
    let got = run(&d, "{}");
    assert_eq!(got, by_hand(""));
    assert!(got.contains("\"id\":\"CF2\""), "{got}");
    assert!(
        got.contains("\"series\":[{"),
        "a CF2 series is found: {got}"
    );
    assert_eq!(got, run(&d, "{}"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn every_parameter_reaches_the_engine() {
    let d = dir("params");
    let unit = run(&d, r#"{"unit":"CH2"}"#);
    assert_eq!(unit, by_hand(r#","unit":"CH2""#));
    assert!(unit.contains("\"id\":\"CH2\""), "{unit}");
    let tol = run(&d, r#"{"tol_mda":0.5}"#);
    assert_eq!(tol, by_hand(r#","tolMDa":0.5"#));
    let members = run(&d, r#"{"min_members":6}"#);
    assert_eq!(members, by_hand(r#","minMembers":6"#));
    assert!(members.contains("\"series\":[]"), "{members}");
    let _ = std::fs::remove_dir_all(&d);
}

const NO: f64 = 29.997_988_62;
const CO: f64 = 27.994_914_62;

/// A ladder of +NO (29.998, not CF2) used to read as a CF2 series with steps [1, 1, 1] (30 / 50 rounds to 1).
#[test]
fn a_ladder_that_is_not_a_whole_number_of_units_is_no_series() {
    let d = dir_of(
        "no",
        &(0..4)
            .map(|i| (300.0 + NO * i as f64, 1.0 + i as f64))
            .collect::<Vec<_>>(),
    );
    let got = run(&d, "{}");
    assert!(got.contains("\"series\":[]"), "{got}");
    let _ = std::fs::remove_dir_all(&d);
}

/// A +CO intruder sits in the KMD window of a true CF2 ladder: only the true members are the series.
#[test]
fn an_intruder_of_another_class_stays_out_of_the_series() {
    let mut pts: Vec<(f64, f64)> = (0..4)
        .map(|i| (300.0 + CF2 * i as f64, 1.0 + i as f64))
        .collect();
    pts.push((300.0 + CO, 2.5));
    let d = dir_of("co", &pts);
    let got = run(&d, "{}");
    let v: serde_json::Value = serde_json::from_str(&got).unwrap();
    let series = v["series"].as_array().unwrap();
    assert_eq!(series.len(), 1, "{got}");
    assert_eq!(
        series[0]["members"],
        serde_json::json!([0, 1, 2, 3]),
        "{got}"
    );
    assert_eq!(series[0]["steps"], serde_json::json!([1, 1, 1]), "{got}");
    assert!(v["rows"][4]["series"].is_null(), "{got}");
    let _ = std::fs::remove_dir_all(&d);
}
