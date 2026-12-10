//! `feat/table` `tags` (ROW-TAGS) on the same environment as `tests/feat.rs` (a child module of it, so the file stays under the size limit).
use super::*;

/// `feat/table` `tags` (ROW-TAGS): the app answers with the `tags/1` of the engine function (`tags_json`) that the `.wasm` `slots` and `mzlab-cli table tag` run
/// (tests/test_feat_slots_wasm.py compares those with it), edit after edit, and says `error.rowNotFound` for a row the table does not have.
#[test]
fn tags_route_is_the_engine_function_of_the_cli_and_the_wasm() {
    use mzlab_ops::run::table::core as t;
    let e = setup();
    let (_, table) = detect_and_align(&e);
    let list: Vec<Value> = NAMES
        .iter()
        .map(|n| json!({"name": n, "sha256": ""}))
        .collect();
    let samples = e.r(
        "feat/table",
        json!({"kind": "samples", "files": json!({"files": list}).to_string()}),
    );
    let view = e.json(
        "feat/table",
        json!({"kind": "view", "samples": samples.as_str(), "spec": ""}),
    );
    let id = view["rows"][0].as_u64().unwrap();
    let mut doc = String::new();
    for (op, word) in [
        ("add", "check"),
        ("add", "TP?"),
        ("remove", "check"),
        ("undo", ""),
    ] {
        let request =
            json!({"doc": doc, "op": op, "id": id, "word": word, "actor": "agent"}).to_string();
        let got = e.r(
            "feat/table",
            json!({"kind": "tags", "samples": samples.as_str(), "request": request}),
        );
        let want = t::tags_json(
            &mut Slice(&table),
            table.len() as u64,
            samples.as_str(),
            &request,
        )
        .unwrap();
        assert_eq!(got, want, "{op} {word}");
        doc = got;
    }
    let d: Value = serde_json::from_str(&doc).unwrap();
    assert_eq!(d["tags"], json!({ id.to_string(): ["TP?", "check"] }));
    assert_eq!(d["log"].as_array().unwrap().len(), 2);
}
