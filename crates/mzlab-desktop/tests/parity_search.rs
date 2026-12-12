//! The answer of the search box (`api/search`, op `lr_search`, `search/1`) in the app and in the site: the same requests (invented numbers,
//! lists and tables) go to the app, to the core function `mzlab-cli search` calls and, when `MZLAB_WASM_PKG` names the built `.wasm` (see
//! `parity_routes.rs`), to the engine module of the site; the answers must be the same bytes, or the same error key.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

/// Thirty requests: numbers, jumps, formulas, ions, names and feature IDs, with and without a table, at both resolutions, and broken ones.
fn bodies() -> Vec<String> {
    let contam = json!([{"name": "Solvent cluster A", "adduct": "[M+H]+", "mz": 120.5012, "pol": 1},
        {"name": "Plasticizer B", "adduct": "[M+Na]+", "mz": 301.1404, "pol": 1}, {"name": "Acid C", "adduct": "[M-H]-", "mz": 255.2330, "pol": -1},
        {"name": "No mass", "adduct": "", "pol": 0}]);
    let names = json!([{"name": "Dibutyl phthalate (DBP)", "formula": "C16H22O4", "adduct": "[M+Na]+"},
        {"name": "Dibutyl phthalate (DBP)", "formula": "C16H22O4", "adduct": "[M+H]+"}, {"name": "Polyethylene glycol n=3", "formula": "C2H4Ox3", "adduct": "[M+NH4]+"},
        {"name": "Tributyl phosphate", "formula": "C12H27O4P", "adduct": "[M+H]+"}]);
    let table = json!([{"id": "1", "mz": 181.0707, "rt": 2.0}, {"id": "2", "mz": 203.0526, "rt": 2.05}, {"id": 3, "mz": 301.1405, "rt": 7.4},
        {"id": "4", "mz": 412.25, "rt": 1.5}, {"id": "5", "mz": 18.034, "rt": 0.6}]);
    let page = |text: &str, hr: Value, with_table: bool| {
        let mut b = json!({"text": text, "hr": hr, "pol": "+", "scans": true, "rt_range": [0.2, 30.0], "contam": contam, "names": names});
        if with_table {
            b["table"] = table.clone();
        }
        b.to_string()
    };
    let mut v = Vec::new();
    for (t, hr, tb) in [
        ("18", Value::Null, false),
        ("18.0106", Value::Null, false),
        ("17.0265", json!(true), true),
        ("120.50", json!(false), false),
        ("120.5013", json!(true), true),
        ("301.1404", json!(true), true),
        ("−22,9892", json!(true), false),
        ("7.4", json!(false), true),
        ("m/z 305.2", Value::Null, false),
        ("mz=181,0707", json!(true), true),
        ("rt 2", Value::Null, true),
        ("1.5 min", Value::Null, true),
        ("t: 40", Value::Null, false),
        ("C6H12O6", json!(true), false),
        ("C6H12O6", json!(false), true),
        ("C6H12O6+Na", json!(true), true),
        ("C9H8O4-H", json!(true), false),
        ("C9H8O4 [M-H]-", json!(false), true),
        ("Ca(OH)2", json!(true), false),
        ("CO", json!(true), false),
        ("C99Xx", json!(true), false),
        ("phthalate", json!(true), true),
        ("dbp", json!(false), true),
        ("glycol", json!(true), false),
        ("smoothing", json!(true), false),
        ("feature 3", json!(true), true),
        ("#4", json!(false), true),
        ("row 9", json!(true), true),
        ("", Value::Null, false),
    ] {
        v.push(page(t, hr, tb));
    }
    // the page asks first without the lists, then with the one the engine names; a negative-only session and bad requests
    v.push(json!({"text": "18"}).to_string());
    v.push(json!({"text": "phthalate", "scans": true}).to_string());
    v.push(json!({"text": "C6H12O6", "pol": "-", "hr": true, "scans": false}).to_string());
    v.push(json!({"text": "18", "tol_ppm": 0, "contam": []}).to_string());
    v.push(json!({"text": "18", "table": 3}).to_string());
    v.push("{}".into());
    v.push("not json".into());
    v
}

fn on_app(st: &State, body: &str) -> Result<String, String> {
    match st.rpc("lr_search", &json!({"body": body}), &[]) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

#[test]
fn the_app_gives_the_answer_of_the_core_and_the_same_error_keys() {
    let st = State::new();
    let bodies = bodies();
    assert!(bodies.len() >= 25);
    for body in &bodies {
        let core = mzlab_core::search_box::route(body).map_err(|e| e.key.to_string());
        assert_eq!(on_app(&st, body), core, "{body}");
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
        .map(|b| json!({"op": "lr_search", "body": b}))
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
    for (body, w) in bodies().iter().zip(&wasm) {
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
        assert_eq!(on_app(&st, body), site, "{body}");
    }
}
