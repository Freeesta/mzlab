//! The text reader (`api/read`, op `lr_read`, `read/1`) in the app and in the site: the same bodies go to the app, to the core function the CLI uses
//! and, when `MZLAB_WASM_PKG` names the built `.wasm` (see `parity_routes.rs`), to the module of the site; the answers must be the same bytes.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

/// Typed texts of every kind (invented values), contexts with `want`, `pol` and `ans`, failures and a broken request.
fn bodies() -> Vec<(&'static str, String)> {
    let texts = [
        "305.12",
        "305,12",
        "0.5",
        "-18",
        "m/z 305.12",
        "mz: 305,12",
        "305.12 5 ppm",
        "305.12 ±0.01",
        "305.12 +- 0.01 Da",
        "305.12 10 mDa",
        "rt 4.2",
        "t 4.2",
        "4.2 min",
        "rt 4.2 min",
        "250.8-251.5",
        "250.8 - 251.5",
        "rt 4-5",
        "4-5 min",
        "m/z 250.8-251.5",
        "288.2+16",
        "288.2-16",
        "2*3",
        "(2+3)x4",
        "10/4",
        "Ans*2+1",
        "1,5×2",
        "C6H12O6",
        "C6H12O6+Na",
        "C9H8O4 [M-H]-",
        "C9H8O4 [2M+H]+",
        "C9H8O4+2H",
        "C9H8O4+H-H2O",
        "C8H11N4O2+",
        "C9H8O4-18",
        "C9H8O4+Na+16",
        "co",
        "CO",
        "no",
        "ch3oh",
        "CCO",
        "CC(=O)Oc1ccccc1C(=O)O",
        "C1=CC=CC=C1",
        "InChI=1S/C2H6O/c1-2-3/h3H,2H2,1H3",
        "Zn(HCOO)2",
        "",
        "hello",
        "C6H12O6+Xq",
        "C6H12Zz6",
        "2+",
        "(2+3",
        "2)",
        "5/0",
        "m/z 0.2",
        "rt 4 5 ppm",
        "InChI=2/x",
    ];
    let mut v: Vec<(&str, String)> = texts
        .iter()
        .map(|t| ("lr_read", json!({"text": t, "hr": true}).to_string()))
        .collect();
    for (t, extra) in [
        ("305.12", json!({"want": ["mz"]})),
        ("C6H12O6", json!({"want": ["mz"]})),
        ("C9H8O4", json!({"pol": -1})),
        ("C9H8O4", json!({"pol": 1, "hr": false})),
        ("Ans*2", json!({"ans": 5})),
        ("CCO", json!({"want": ["smiles", "name"]})),
    ] {
        let mut r = json!({"text": t});
        r.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        v.push(("lr_read", r.to_string()));
    }
    v.push(("lr_read", "{}".into()));
    v.push(("lr_read", "not json".into()));
    v
}

fn core(_op: &str, body: &str) -> mzlab_core::error::Result<String> {
    mzlab_core::textread::route(body)
}

fn on_app(st: &State, op: &str, body: &str) -> Result<String, String> {
    match st.rpc(op, &json!({"body": body}), &[]) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

#[test]
fn the_app_gives_the_answer_of_the_core_and_the_same_error_keys() {
    let st = State::new();
    for (op, body) in bodies() {
        let core = core(op, &body).map_err(|e| e.key.to_string());
        assert_eq!(on_app(&st, op, &body), core, "{op} {body}");
    }
}

#[test]
fn the_app_gives_the_same_bytes_as_the_wasm() {
    let Ok(pkg) = std::env::var("MZLAB_WASM_PKG") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let plan: Vec<Value> = bodies()
        .iter()
        .map(|(op, b)| json!({"op": op, "body": b}))
        .collect();
    let file = dir.path().join("plan.json");
    std::fs::write(&file, serde_json::to_string(&plan).unwrap()).unwrap();
    let empty = dir.path().join("empty");
    std::fs::write(&empty, b"").unwrap();
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/rotte_wasm_node.js"))
        .arg(&pkg)
        .arg(&empty)
        .arg(&empty)
        .arg(&file)
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let wasm: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    let st = State::new();
    for ((op, body), w) in bodies().iter().zip(&wasm) {
        let site = match w["s"].as_str() {
            Some(s) => Ok(s.to_string()),
            None => {
                let e = w["e"].as_str().unwrap_or("");
                Err(serde_json::from_str::<Value>(e)
                    .ok()
                    .and_then(|j| j["error_key"].as_str().map(String::from))
                    .unwrap_or_else(|| e.to_string()))
            }
        };
        assert_eq!(on_app(&st, op, body), site, "{op} {body}");
    }
}

#[test]
fn the_table_has_at_least_forty_cases() {
    assert!(bodies().len() >= 40);
}
