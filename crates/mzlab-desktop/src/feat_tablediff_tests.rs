//! The app route `feat/table` `diff` on the committed tables of `mzlab-feat/tests/data/tablediff`: table A held as a Flow table is, table B held by the
//! page from a file, and the answer is the `tablediff/1` (and CSV) bytes of `mzlab-cli table diff` and of the engine golden.

use serde_json::json;

use crate::engine::State;
use crate::feat::sha_hex;
use crate::flow_run::to_base64;
use crate::rpc::Answer;

fn data(n: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../mzlab-feat/tests/data/tablediff")
        .join(n)
}

fn app(params: &str, csv: bool) -> String {
    let st = State::new();
    let (a, b) = (
        std::fs::read(data("a.mzfeat")).unwrap(),
        std::fs::read(data("b.mzfeat")).unwrap(),
    );
    let samples = std::fs::read_to_string(data("samples.json")).unwrap();
    for t in [&a, &b] {
        st.op_feat(
            "feat/table",
            &json!({"kind": "hold", "sha256": sha_hex(t), "base64": to_base64(t)}),
        )
        .unwrap();
    }
    let p = json!({"kind": "diff", "sha256": sha_hex(&a), "other_sha256": sha_hex(&b), "params": params, "samples": samples, "csv": csv});
    match st.op_feat("feat/table", &p).unwrap() {
        Answer::Text(t) => t,
        _ => panic!("a text"),
    }
}

fn cli(extra: &[&str]) -> String {
    let mut a: Vec<String> = vec!["table".into(), "diff".into()];
    for n in ["a.mzfeat", "b.mzfeat"] {
        a.push(data(n).to_string_lossy().into_owned());
    }
    a.extend([
        "--samples".to_string(),
        data("samples.json").to_string_lossy().into_owned(),
    ]);
    a.extend(extra.iter().map(|s| s.to_string()));
    let o = mzlab_cli::execute(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    String::from_utf8(o.stdout).unwrap()
}

#[test]
fn the_app_gives_the_bytes_of_the_cli_and_of_the_golden() {
    let got = app("", false);
    assert_eq!(
        got.as_bytes(),
        std::fs::read(data("tablediff.json")).unwrap()
    );
    assert_eq!(got + "\n", cli(&["--json"]));
    let with = app(r#"{"rt_tol":0.3}"#, false);
    assert_eq!(with + "\n", cli(&["--set", "rt_tol=0.3"]));
    let csv = app(r#"{"list_kept":1}"#, true);
    assert_eq!(csv, cli(&["--format", "csv", "--set", "list_kept=1"]));
}

#[test]
fn without_the_other_table_the_answer_is_the_state_key() {
    let st = State::new();
    let a = std::fs::read(data("a.mzfeat")).unwrap();
    st.op_feat(
        "feat/table",
        &json!({"kind": "hold", "sha256": sha_hex(&a), "base64": to_base64(&a)}),
    )
    .unwrap();
    let e = st
        .op_feat(
            "feat/table",
            &json!({"kind": "diff", "sha256": sha_hex(&a), "other_sha256": "00"}),
        )
        .err()
        .unwrap();
    assert_eq!(e.key, "error.featState");
}
