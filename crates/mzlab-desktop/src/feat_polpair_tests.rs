//! The app route `feat/polpair` on the committed tables of `mzlab-feat/tests/data/polpair`: the same `polpair/1` bytes as `mzlab-cli table polpair`
//! (and as the golden of the engine), with the defaults and with parameters.

use serde_json::json;

use crate::engine::State;
use crate::rpc::Answer;

fn data(n: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../mzlab-feat/tests/data/polpair")
        .join(n)
}

/// The app answer: the positive run kept (`stash`), the negative one held, then `pair` with `pol` = 1.
fn app(params: Option<&str>) -> String {
    let st = State::new();
    let (pos, neg) = (
        std::fs::read(data("pos.mzfeat")).unwrap(),
        std::fs::read(data("neg.mzfeat")).unwrap(),
    );
    st.feat_lock().table = Some(pos);
    st.op_feat("feat/polpair", &json!({"step": "stash"}))
        .unwrap();
    st.feat_lock().table = Some(neg);
    let mut p = json!({"step": "pair", "pol": 1});
    if let Some(t) = params {
        p["params"] = json!(t);
    }
    match st.op_feat("feat/polpair", &p).unwrap() {
        Answer::Text(t) => t,
        _ => panic!("a text"),
    }
}

fn cli(extra: &[&str]) -> String {
    let mut a: Vec<String> = vec!["table".into(), "polpair".into()];
    a.push(data("pos.mzfeat").to_string_lossy().into_owned());
    a.push(data("neg.mzfeat").to_string_lossy().into_owned());
    a.extend(extra.iter().map(|s| s.to_string()));
    let o = mzlab_cli::execute(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    String::from_utf8(o.stdout).unwrap()
}

#[test]
fn the_app_gives_the_bytes_of_the_cli_and_of_the_golden() {
    let got = app(None);
    assert_eq!(got.as_bytes(), std::fs::read(data("polpair.json")).unwrap());
    assert_eq!(got + "\n", cli(&[]));
    let with = app(Some(r#"{"trend":false,"rt_tol":1.5}"#));
    assert_eq!(
        with + "\n",
        cli(&["--set", "trend=off", "--set", "rt_tol=1.5"])
    );
}
