//! The reader of typed text in the app: the route `lr_read` (what the page posts to `api/read`) answers the bytes of `tests/dati/text_read.json`, which the lazy
//! `.wasm` `textread` and `mzlab-cli ion read` are held to as well (tests/test_text_read_wasm.py). Invented values only.

use mzlab_core::json::{parse, write_value, Out};
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

fn app(st: &State, body: &str) -> Result<String, String> {
    match st.rpc("lr_read", &json!({"body": body}), &[]) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(_) => Err("not a text".into()),
        Err(e) => Err(format!("{e:?}")),
    }
}

#[test]
fn the_app_answers_the_fixture_byte_for_byte() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/dati/text_read.json"
    ))
    .unwrap();
    let fx = parse(text.as_bytes()).unwrap();
    let cases = fx.get("cases").unwrap().arr();
    assert!(cases.len() >= 40);
    let st = State::new();
    for c in cases {
        let mut o = Out::default();
        write_value(&mut o, c.get("request").unwrap());
        let want = c.get("answer").and_then(|a| a.str()).unwrap();
        assert_eq!(
            app(&st, &o.0).unwrap(),
            want,
            "{}",
            c.get("name").and_then(|n| n.str()).unwrap()
        );
    }
}

#[test]
fn a_request_without_text_fails_with_its_key() {
    let st = State::new();
    assert!(app(&st, r#"{"hr":true}"#)
        .unwrap_err()
        .contains("err.read.input"));
}
