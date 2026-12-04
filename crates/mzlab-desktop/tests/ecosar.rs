//! The route `feat/grafo` with `kind: "ecosar"` gives the bytes of `tests/dati/ecosar.json` (the input list, the predictions and the joined table), which
//! `mzlab-cli mol ecosar --json` (crates/mzlab-cli/src/mol_ecosar_cmd_tests.rs) and the molkit `.wasm` (tests/test_ecosar_wasm.py) give too.

use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

fn ask(request: serde_json::Value) -> Result<String, String> {
    match State::new().rpc(
        "feat/grafo",
        &json!({"kind": "ecosar", "request": request}),
        &[],
    ) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn ecosar_route_gives_the_bytes_of_the_fixture() {
    let fx: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/dati/ecosar.json")).unwrap();
    let want = |k: &str, m: &str| fx[k][m].as_str().unwrap().to_string();
    let structures = read(fx["export"]["file"].as_str().unwrap());
    assert_eq!(
        ask(json!({"structures": structures})).unwrap(),
        want("export", "input")
    );
    let result = read(fx["read"]["file"].as_str().unwrap());
    assert_eq!(ask(json!({"read": result})).unwrap(), want("read", "list"));
    let table = read(fx["table"]["file"].as_str().unwrap());
    assert_eq!(
        ask(json!({"read": result, "table": table})).unwrap(),
        want("table", "out")
    );
    assert_eq!(
        ask(json!({"read": "a,b\n1,2\n"})).unwrap_err(),
        "error.ecosar.columns"
    );
}
