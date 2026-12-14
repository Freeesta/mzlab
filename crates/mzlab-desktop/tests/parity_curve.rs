//! The Calibration view of the Data tab in the app: the route `lr_curve` (what the page posts to `api/curve`) answers the golden bytes of
//! `curve_route_tests.rs`, which `flow run` (flow_curve_tests.rs) and the site's `quan_curve` (tests/test_flowcal_curve_wasm.py) give too.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;
use std::path::Path;

fn data(name: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/data/quan_curve")
            .join(name),
    )
    .unwrap()
    .replace("\r\n", "\n") // a Windows checkout writes CRLF
}

fn on_app(body: &str) -> String {
    match State::new().rpc("lr_curve", &json!({ "body": body }), &[]) {
        Ok(Answer::Text(t)) => t,
        other => panic!("{:?}", other.map(|_| ()).map_err(|e| e.key)),
    }
}

#[test]
fn the_app_gives_the_golden_answer_and_errors_as_their_key() {
    let params = json!({"istd": "IS", "weight": "1/x", "exclude": "A|std5|tip clogged"});
    let body = json!({"params": params, "responses": data("peaks.csv"), "standards": data("samples.json")});
    assert_eq!(on_app(&body.to_string()), data("answer.json"));
    let bad = on_app(&json!({"responses": data("peaks.csv")}).to_string());
    assert!(
        bad.starts_with("E{") && bad.contains("err.flow.curve.standards"),
        "{bad}"
    );
}
