//! The blank-filter summary of `flow run`: one stderr line and the `blank` member of the step in `flowrun/1`, the same three numbers, on the invented
//! table of `flow_table_tests.rs` (one contaminant row in the blank among four). A plan with no blank rule has neither.

use mzlab_core::json::{parse, Value};
use mzlab_core::samples as core_samples;

use crate::flow_run_tests::{flow_run, p};
use crate::flow_table_tests::{files, table};

fn run(tag: &str, params: &str) -> (crate::Outcome, std::path::PathBuf) {
    let d = std::env::temp_dir().join(format!("mzlab_cli_blank_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("data")).unwrap();
    std::fs::write(d.join("data/table.mzfeat"), table()).unwrap();
    let named: Vec<_> = files()
        .into_iter()
        .map(|(n, s)| (n, s, String::new()))
        .collect();
    std::fs::write(
        d.join("data/samples.json"),
        core_samples::to_json(&core_samples::propose(&named)),
    )
    .unwrap();
    let plan = format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"table.mzfeat","type":"table"}},{{"name":"samples.json","type":"samples"}}],"steps":[
        {{"id":"f","step":"table.filter@1","in":{{"table":"file:table.mzfeat","samples":"file:samples.json"}},"params":{params}}}]}}"#
    );
    std::fs::write(d.join("plan.json"), plan).unwrap();
    let (plan, data, out) = (d.join("plan.json"), d.join("data"), d.join("out"));
    let o = flow_run(&[p(&plan), "--in", p(&data), "--out", p(&out), "--json"]);
    (o, d)
}

#[test]
fn the_blank_filter_says_kept_dropped_and_fold_on_stderr_and_in_the_json_report() {
    let (o, d) = run("on", r#"{"blank_ratio":3}"#);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stderr
            .contains("blank filter f: kept 3, dropped 1, fold 3\n"),
        "{}",
        o.stderr
    );
    assert!(
        o.stderr.lines().last().unwrap().starts_with("done: "),
        "the closing line stays last"
    );
    let v: Value = parse(&o.stdout).unwrap();
    let step = &v.get("steps").unwrap().arr()[0];
    let b = step.get("blank").unwrap();
    let n = |k: &str| b.get(k).and_then(Value::f64).unwrap();
    assert_eq!((n("kept"), n("dropped"), n("fold")), (3.0, 1.0, 3.0));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn without_a_blank_rule_there_is_no_blank_line_and_no_member() {
    let (o, d) = run("off", r#"{"min_detected":1}"#);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(!o.stderr.contains("blank filter"), "{}", o.stderr);
    assert!(!String::from_utf8_lossy(&o.stdout).contains("\"blank\""));
    let _ = std::fs::remove_dir_all(&d);
}
