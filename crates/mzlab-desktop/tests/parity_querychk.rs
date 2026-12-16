//! The checks of a library query (`api/querychk`, op `lr_querychk`, `querychecks/1`) in the app and in the site: the same bodies go to the app and to the core
//! function the CLI uses and the answers must be the same bytes; the lazy `.wasm` of the site is held to the same fixture by `tests/test_querychk_wasm.py`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;

/// Requests with invented MS1 peaks (no real data), every option once, and failures.
fn bodies() -> Vec<String> {
    let ms1 = json!([
        [250.1, 1000.0],
        [251.1, 120.0],
        [252.1, 15.0],
        [250.6, 300.0]
    ]);
    let with = |extra: Value| {
        let mut r = json!({"precursor": 250.1, "window": [249.6, 252.6], "ms1": ms1});
        r.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        r.to_string()
    };
    vec![
        with(json!({})),
        with(json!({"formulas": ["C10H13N2O3", "C9H9N4O2"], "charge": 1})),
        with(json!({"formulas": ["C10H13N2O3"], "hr": false, "tag": {"scan": 7}})),
        with(json!({"formulas": ["Xx9"]})),
        json!({"precursor": 250.1, "ms1": []}).to_string(),
        json!({"precursor": 250.1, "ms1": [[250.1, 1.0]], "charge": -1}).to_string(),
        with(json!({"charge": 0})),
        with(json!({"window": [3, 1]})),
        "not json".into(),
        "{}".into(),
    ]
}

fn on_app(st: &State, body: &str) -> Result<String, String> {
    match st.rpc("lr_querychk", &json!({"body": body}), &[]) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

#[test]
fn the_app_gives_the_answer_of_the_core_and_the_same_error_keys() {
    let st = State::new();
    for b in bodies() {
        let core = mzlab_feat::interp::querychk_route::route(&b).map_err(|e| e.key.to_string());
        assert_eq!(on_app(&st, &b), core, "{b}");
    }
}

/// The fixture the lazy `.wasm` `querychk` is held to. `MZLAB_BLESS_QUERYCHK=1` rewrites it after an intended change.
#[test]
fn the_fixture_holds_the_answer_of_the_core_for_every_body() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/dati/query_checks.json");
    let cases: Vec<Value> = bodies()
        .iter()
        .map(|b| {
            let a = mzlab_feat::interp::querychk_route::route(b).map_err(|e| e.to_json());
            json!({"request": b, "answer": a.clone().ok(), "error": a.err()})
        })
        .collect();
    let doc = json!({"cases": cases});
    if std::env::var_os("MZLAB_BLESS_QUERYCHK").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
    }
    let have: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        have, doc,
        "run with MZLAB_BLESS_QUERYCHK=1 after an intended change"
    );
}
