//! The `states` parameter of `table.pca@1` and `table.compare@1`: no parameter (or every state) keeps the bytes, a narrower list turns the cells in the other
//! states into missing areas in the plan and in the browser function alike, `prov/1` names the states, and `below_loq` (no table cell has it) is refused.

use std::path::Path;

use mzlab_core::json::Value;
use mzlab_core::samples;
use mzlab_feat::flow_compare::compare_text;
use mzlab_feat::flow_stat::pca_text;

use crate::flow_stats_tests::{campioni_2, states::table, NAMES};

const ALL: &str = r#""states":["detected","forced","filled","absent","na"]"#;

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_pcs_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    std::fs::write(d.join("table.mzfeat"), table()).unwrap();
    std::fs::write(d.join("samples.json"), samples::to_json(&campioni_2())).unwrap();
    d
}

fn run(d: &Path, step: &str, params: &str) -> (String, String) {
    let plan = format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"table.mzfeat","type":"table"}},{{"name":"samples.json","type":"samples"}}],"steps":[
        {{"id":"s","step":"{step}@1","in":{{"table":"file:table.mzfeat","samples":"file:samples.json"}},"params":{params}}}]}}"#
    );
    let (_, prov) = crate::flow::run_plan(plan.as_bytes(), d, &d.join("work"), 1, None).unwrap();
    (
        std::fs::read_to_string(d.join("work/s.json")).unwrap_or_default(),
        prov,
    )
}

fn st(v: &str) -> Vec<(String, Value)> {
    vec![("states".to_string(), Value::Str(v.into()))]
}

fn cmp_params(states: Option<&str>) -> Vec<(String, Value)> {
    let mut p = states.map(st).unwrap_or_default();
    p.push(("ref".into(), Value::Str("ref_*".into())));
    p.push(("blank".into(), Value::Str("blank*".into())));
    p
}

#[test]
fn pca_default_keeps_the_bytes_and_a_narrow_list_changes_them() {
    let d = dir("pca");
    let samples = samples::to_json(&campioni_2());
    let (text, prov) = run(&d, "table.pca", "{}");
    assert!(prov.contains(ALL), "{prov}");
    assert_eq!(text, pca_text(&[], &table(), samples.as_bytes()).unwrap());
    let (all, _) = run(
        &d,
        "table.pca",
        r#"{"states":"na,absent,filled,forced,detected"}"#,
    );
    assert_eq!(all, text, "naming every state is the default");
    let (narrow, prov) = run(&d, "table.pca", r#"{"states":"detected,absent"}"#);
    assert_ne!(narrow, text, "the filled cells no longer count");
    assert!(prov.contains(r#""states":["detected","absent"]"#), "{prov}");
    assert_eq!(
        narrow,
        pca_text(&st("detected,absent"), &table(), samples.as_bytes()).unwrap()
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn compare_default_keeps_the_bytes_and_a_narrow_list_changes_them() {
    let d = dir("cmp");
    let s = samples::to_json(&campioni_2());
    let by_hand = |p: &[(String, Value)]| compare_text(p, "t.mzfeat", &table(), Some(s.as_bytes()));
    let default = by_hand(&cmp_params(None)).unwrap();
    assert_eq!(
        by_hand(&cmp_params(Some("detected,forced,filled,absent,na"))).unwrap(),
        default
    );
    let narrow = by_hand(&cmp_params(Some("filled,absent"))).unwrap();
    assert_ne!(narrow, default, "the detected cells no longer count");
    let (text, prov) = run(
        &d,
        "table.compare",
        r#"{"ref":"ref_*","blank":"blank*","states":"filled,absent"}"#,
    );
    assert!(prov.contains(r#""states":["filled","absent"]"#), "{prov}");
    assert!(!text.is_empty() && NAMES.len() == 7);
    let (_, prov) = run(&d, "table.compare", r#"{"ref":"ref_*","blank":"blank*"}"#);
    assert!(prov.contains(ALL), "{prov}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn below_loq_and_other_words_are_refused_with_a_key() {
    let d = dir("bad");
    let (out, prov) = run(&d, "table.pca", r#"{"states":"detected,below_loq"}"#);
    assert!(
        out.is_empty() && prov.contains("error.stats.param"),
        "{prov}"
    );
    let (out, prov) = run(
        &d,
        "table.compare",
        r#"{"ref":"ref_*","blank":"blank*","states":"below_loq"}"#,
    );
    assert!(
        out.is_empty() && prov.contains("err.compare.param"),
        "{prov}"
    );
    let (_, prov) = run(&d, "table.pca", r#"{"states":"present"}"#);
    assert!(prov.contains("error.stats.param"), "{prov}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_csv_has_no_cell_states() {
    let p = cmp_params(Some("detected"));
    let e = compare_text(&p, "t.csv", b"id,mz\n", None).unwrap_err();
    assert_eq!(e.key, "err.compare.param");
}
