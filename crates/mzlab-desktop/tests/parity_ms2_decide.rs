//! One manual MS2 link or unlink in the app (`rpc.rs` op `ms2decide`, the buttons of the ms2links/1 view) is the text `mzlab-cli spectrum link`
//! writes for the same decision, and a bad decision is the same error key. The site leg is `tests_e2e/e2e_flow_ms2links_ui.py` and `tests/test_ms2links_wasm.py`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

const BEFORE: &str = include_str!("../../mzlab-feat/tests/data/ms2links/decisions.json");

fn app(st: &State, before: &str, decision: serde_json::Value) -> String {
    match st
        .rpc(
            "ms2decide",
            &json!({"before": before, "decision": decision.to_string()}),
            &[],
        )
        .unwrap()
    {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    }
}

fn cli(before: &std::path::Path, args: &[&str], out: &std::path::Path) -> String {
    let mut a = vec!["spectrum", "link", before.to_str().unwrap()];
    a.extend_from_slice(args);
    a.extend_from_slice(&["--out", out.to_str().unwrap()]);
    let o = mzlab_cli::execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(o.code, 0, "{}", o.stderr);
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn the_app_and_the_cli_write_the_same_decisions() {
    let dir = tempfile::tempdir().unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    let before = dir.path().join("before.json");
    std::fs::write(&before, BEFORE).unwrap();
    let unlink = app(
        &st,
        BEFORE,
        json!({"op": "unlink", "row": 2, "file": "ms2.mzML", "precursor": 250.2, "ce": 20, "note": "wrong ion"}),
    );
    let want = cli(
        &before,
        &[
            "--unlink",
            "--row",
            "2",
            "--file",
            "ms2.mzML",
            "--precursor",
            "250.2",
            "--ce",
            "20",
            "--note",
            "wrong ion",
        ],
        &dir.path().join("a.json"),
    );
    assert_eq!(unlink, want);
    // a link after it, from an empty start as the view's first click on a run without decisions
    let link = app(
        &st,
        "",
        json!({"op": "link", "row": 3, "file": "ms2.mzML", "precursor": 400.4, "ce": null, "rt": 3.0, "note": ""}),
    );
    let want = cli(
        &dir.path().join("missing.json"),
        &[
            "--row",
            "3",
            "--file",
            "ms2.mzML",
            "--precursor",
            "400.4",
            "--rt",
            "3",
        ],
        &dir.path().join("b.json"),
    );
    assert_eq!(link, want);
    let bad = st
        .rpc(
            "ms2decide",
            &json!({"before": "", "decision": r#"{"op":"move","row":1,"file":"a","precursor":1}"#}),
            &[],
        )
        .err()
        .unwrap();
    assert_eq!(bad.key, "err.ms2links.decision");
}
