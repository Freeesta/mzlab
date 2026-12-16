//! The formulas of MS2 peaks (`api/ms2annot`, op `lr_ms2annot`, `ms2-annot/1`) in the app and in the site: the same bodies go to the app and to the core
//! function the CLI uses and the answers must be the same bytes; the lazy `.wasm` of the site is held to the same fixture by `tests/test_ms2annot_wasm.py`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;

/// Requests with invented peaks of the precursor C9H11NO2 [M+H]+ (amino-acid-like), every option once, and failures.
fn bodies() -> Vec<String> {
    let peaks = json!([
        [166.0863, 100.0],
        [149.0597, 40.0],
        [120.0808, 1000.0],
        [103.0542, 300.0],
        [91.5, 8.0],
        [77.0386, 25.0]
    ]);
    let with = |extra: Value| {
        let mut r = json!({"formula": "C9H11NO2", "peaks": peaks});
        r.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        r.to_string()
    };
    let mut v = vec![
        with(json!({})),
        with(json!({"adduct": "[M+Na]+", "tol": 10})),
        with(json!({"res": "lr"})),
        with(json!({"tol": 3, "unit": "mda", "max": 2})),
        with(json!({"elements": "O:0-1,N:0-1", "dbe": [0.5, 10], "ee": "even"})),
        with(json!({"sn": 3, "minrel": 1})),
        with(json!({"ref": {"index": 2}})),
        with(json!({"ref": {"mz": 120.08}, "ref_formula": "C8H10N", "tag": {"scan": 7}})),
        json!({"formula": "C9H11NO2 [M-H]-", "peaks": [[164.0717, 10.0], [147.0452, 5.0]]})
            .to_string(),
        json!({"formula": "C9H11NO2", "peaks": []}).to_string(),
        with(json!({"ref": {"index": 99}})),
        with(json!({"ee": "bad"})),
        json!({"formula": "Xx9", "peaks": []}).to_string(),
        "not json".into(),
    ];
    v.push("{}".into());
    v
}

fn on_app(st: &State, body: &str) -> Result<String, String> {
    match st.rpc("lr_ms2annot", &json!({"body": body}), &[]) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

#[test]
fn the_app_gives_the_answer_of_the_core_and_the_same_error_keys() {
    let st = State::new();
    for b in bodies() {
        let core = mzlab_core::composition::annot_route::route(&b).map_err(|e| e.key.to_string());
        assert_eq!(on_app(&st, &b), core, "{b}");
    }
}

/// The fixture the lazy `.wasm` `ms2annot` is held to: every request with the answer of the core. `MZLAB_BLESS_MS2ANNOT=1` rewrites it after an intended change.
#[test]
fn the_fixture_holds_the_answer_of_the_core_for_every_body() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/dati/ms2_annot.json");
    let cases: Vec<Value> = bodies()
        .iter()
        .map(|b| {
            let a = mzlab_core::composition::annot_route::route(b).map_err(|e| e.to_json());
            json!({"request": b, "answer": a.clone().ok(), "error": a.err()})
        })
        .collect();
    let doc = json!({"cases": cases});
    if std::env::var_os("MZLAB_BLESS_MS2ANNOT").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
    }
    let have: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        have, doc,
        "run with MZLAB_BLESS_MS2ANNOT=1 after an intended change"
    );
}
