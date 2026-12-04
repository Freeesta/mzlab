//! The blank level per m/z band (`lr_estimate_blank` of the app, `mzlab_core::estimates_blank::route` of the CLI, `estimate_blank` of the `hr` .wasm of the site): the bodies of
//! `tests/dati/estimate_blank_bodies.json` give, in the app and the core, the bytes of `tests/dati/estimate_blank_answers.json` (an answer or the error key of a body that is not one);
//! `tests/test_estimate_blank_wasm.py` holds the .wasm to the same file.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;

fn data(name: &str) -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/dati")
        .join(name);
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn the_app_and_the_core_give_the_bytes_of_the_committed_answers() {
    let (bodies, answers) = (
        data("estimate_blank_bodies.json"),
        data("estimate_blank_answers.json"),
    );
    let st = State::new();
    for (b, want) in bodies
        .as_array()
        .unwrap()
        .iter()
        .zip(answers.as_array().unwrap())
    {
        let body = b.to_string();
        let core = mzlab_core::estimates_blank::route(&body).map_err(|e| e.key.to_string());
        let app = match st.rpc("lr_estimate_blank", &json!({"body": body}), &[]) {
            Ok(Answer::Text(t)) => Ok(t),
            Ok(Answer::Bytes(_)) => panic!("bytes"),
            Err(e) => Err(e.key.to_string()),
        };
        assert_eq!(app, core, "{}", &body[..body.len().min(60)]);
        let got = match &core {
            Ok(t) => json!({"s": t}),
            Err(k) => json!({"e": k}),
        };
        assert_eq!(&got, want, "{}", &body[..body.len().min(60)]);
    }
}
