//! The carry-over plan depends on injections, and failed writes retain their cause.
use mzlab_core::samples::{to_json, Sample};

fn carryover(csv: &str, extra: &[&str]) -> mzlab_cli::Outcome {
    let dir = tempfile::tempdir().unwrap();
    let samples = dir.path().join("samples.json");
    let table = dir.path().join("areas.csv");
    let mut blank = Sample::new("B1.mzML", "", 2);
    blank.kind = "blank".into();
    std::fs::write(&samples, to_json(&[blank, Sample::new("S1.mzML", "", 1)])).unwrap();
    std::fs::write(&table, csv).unwrap();
    let mut args = vec![
        "quant".into(),
        "carryover".into(),
        table.display().to_string(),
        "--samples".into(),
        samples.display().to_string(),
    ];
    args.extend(extra.iter().map(|s| s.to_string()));
    mzlab_cli::execute(&args)
}

#[test]
fn header_only_plan_still_lists_the_ordered_blank_pairs() {
    let o = carryover("file,id,area\n", &["--dry-run"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(doc["ids"], serde_json::json!([]));
    assert_eq!(
        doc["blanks"],
        serde_json::json!([{"blank":"B1.mzML","position":1,"previous":"S1.mzML"}])
    );
}

#[test]
fn output_failure_survives_an_unmatched_warning() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("missing/areas.csv");
    let o = carryover(
        "file,id,area\nother,X,5\n",
        &["--out", &out.display().to_string()],
    );
    assert_eq!(o.code, 6);
    assert!(
        o.stderr.contains("areas.csv")
            && o.stderr.contains("unmatched:")
            && o.stderr.contains("other"),
        "{}",
        o.stderr
    );
}

#[test]
fn table_diff_output_failure_is_not_replaced_by_counts() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("missing/comparison.json");
    let data =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mzlab-feat/tests/data/tablediff");
    let o = mzlab_cli::execute(&[
        "table".into(),
        "diff".into(),
        data.join("a.mzfeat").display().to_string(),
        data.join("b.mzfeat").display().to_string(),
        "--out".into(),
        out.display().to_string(),
    ]);
    assert_eq!(o.code, 6);
    assert!(o.stderr.contains("comparison.json"), "{}", o.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(
        doc["message"].as_str().unwrap().contains("comparison.json"),
        "{doc}"
    );
}
