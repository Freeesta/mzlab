//! The panel layout check (`layout_check/1`, op `lr_layout_check`) in the app and in the site: the same requests go to the app's rpc, to the core function
//! `mzlab-cli layout check` uses and, when `MZLAB_WASM_PKG` names the built `.wasm` (see `parity_routes.rs`), to the module of the site; the answers must be the same bytes.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

const TIC: &str = r#"{"schema":"channels/1","channels":[{"id":"tic","family":"tic","ms_level":0,"has_spectra":false},{"id":"srm:300.1>100.1@20","family":"srm","ms_level":2,"has_spectra":false}]}"#;
const SCANS: &str = r#"{"schema":"channels/1","channels":[{"id":"tic","family":"tic","ms_level":0,"has_spectra":false},{"id":"ms1","family":"ms","ms_level":1,"has_spectra":true},{"id":"uv:twc","family":"uv","ms_level":0,"has_spectra":true}]}"#;

fn request(layout: &str, files: &[(&str, &str)]) -> String {
    let f: Vec<Value> = files
        .iter()
        .map(|(n, c)| json!({"name": n, "channels": c}))
        .collect();
    json!({"layout": layout, "files": f}).to_string()
}

/// Requests that cover a good layout on two files, an unknown key, a wrong type, no file, and the errors.
fn bodies() -> Vec<String> {
    let all = r#"{"schema":"layout/1","name":"s","panels":[{"type":"chrom","trace":"tic"},{"type":"mrm"},{"type":"spec"},{"type":"xic","mz":"250.1"},{"type":"map"},{"type":"chrom","trace":"gone"}]}"#;
    vec![
        request(all, &[("a.mzML", TIC), ("b.mzML", SCANS)]),
        request(all, &[]),
        request(
            r#"{"schema":"layout/1","colour":1,"panels":[{"type":"chrom","hue":2}]}"#,
            &[("a.mzML", TIC)],
        ),
        request(
            r#"{"schema":"layout/1","panels":[{"type":"xic","mz":250.1}]}"#,
            &[("a.mzML", SCANS)],
        ),
        request(all, &[("c.mzML", "not json")]),
        request(r#"{"schema":"other/1","panels":[]}"#, &[]),
        request("not json", &[]),
        "not json".to_string(),
    ]
}

fn on_app(st: &State, body: &str) -> Result<String, String> {
    match st.rpc("lr_layout_check", &json!({"body": body}), &[]) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

#[test]
fn the_app_gives_the_text_of_the_core_and_the_same_error_keys() {
    let st = State::new();
    let mut ok = 0;
    for body in bodies() {
        let core = mzlab_core::viewlayout::route(&body).map_err(|e| e.key.to_string());
        assert_eq!(on_app(&st, &body), core, "{}", &body[..body.len().min(60)]);
        ok += core.is_ok() as usize;
    }
    assert_eq!(ok, 5, "five requests answer and three are errors");
}

#[test]
fn the_app_gives_the_same_bytes_as_the_wasm() {
    let Ok(pkg) = std::env::var("MZLAB_WASM_PKG") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let plan: Vec<Value> = bodies()
        .iter()
        .map(|b| json!({"op": "layout_check", "body": b}))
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
        let app = on_app(&st, body);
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
        assert_eq!(app, site, "{}", &body[..body.len().min(60)]);
    }
    assert!(wasm[0]["s"]
        .as_str()
        .unwrap()
        .contains("\"schema\":\"layout_check/1\""));
}
