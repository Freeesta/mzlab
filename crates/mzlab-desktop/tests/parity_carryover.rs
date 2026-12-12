//! The carry-over table (`carryover/1`, `samples` op `carryover`) in the app, in the CLI and in the site: the same requests go to the app's rpc
//! (`lr_samples`), to the core function `mzlab-cli quant carryover` uses and, when `MZLAB_WASM_PKG` names the built `.wasm` (see `parity_routes.rs`),
//! to the `rotte` module of the site; the answers must be the same bytes. Data: the synthetic sequence of `tests/data/carryover/`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

fn data(name: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/data/carryover")
            .join(name),
    )
    .unwrap()
    .replace("\r\n", "\n") // a Windows checkout writes CRLF
}

/// The sequence with and without a threshold, a manual-integration table, and the refusals.
fn bodies() -> Vec<String> {
    let s: Value = serde_json::from_str(&data("samples.json")).unwrap();
    let manual = "channel,sample,label,area,file\nXIC 1,S2,p,100,S2.mzML\nXIC 1,W1,p,5,W1.mzML\nXIC 1,sum,,105,\n";
    vec![
        json!({"samples": s, "table": data("areas.csv")}).to_string(),
        json!({"samples": s, "table": data("areas.csv"), "threshold_pct": 1}).to_string(),
        json!({"samples": s, "table": manual}).to_string(),
        json!({"samples": s, "table": data("areas.csv"), "threshold_pct": 1, "format": "csv"})
            .to_string(),
        json!({"samples": s, "table": "file,id\nS1.mzML,a\n"}).to_string(),
        json!({"samples": s, "table": data("areas.csv"), "threshold_pct": -1}).to_string(),
        json!({"samples": {"schema": "x"}, "table": ""}).to_string(),
    ]
}

fn on_app(st: &State, body: &str) -> Result<String, String> {
    match st.rpc(
        "lr_samples",
        &json!({"cop": "carryover", "body": body}),
        &[],
    ) {
        Ok(Answer::Text(t)) => Ok(t),
        Ok(Answer::Bytes(_)) => panic!("bytes"),
        Err(e) => Err(e.key.to_string()),
    }
}

#[test]
fn the_app_gives_the_report_of_the_core_and_the_same_error_keys() {
    let st = State::new();
    let mut ok = 0;
    for body in bodies() {
        let core =
            mzlab_core::samples::route_all("carryover", &body).map_err(|e| e.key.to_string());
        assert_eq!(on_app(&st, &body), core, "{}", &body[..body.len().min(80)]);
        ok += core.is_ok() as usize;
    }
    assert_eq!(ok, 4, "four requests answer and three are errors");
    assert_eq!(
        on_app(&st, &bodies()[0]).unwrap(),
        data("carryover.json"),
        "the bytes the CLI test compares too"
    );
}

#[test]
fn the_app_gives_the_same_bytes_as_the_wasm() {
    let Ok(pkg) = std::env::var("MZLAB_WASM_PKG") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let plan: Vec<Value> = bodies()
        .iter()
        .map(|b| json!({"op": "lr_samples", "cop": "carryover", "body": b}))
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
        assert_eq!(on_app(&st, body), site, "{}", &body[..body.len().min(80)]);
    }
    assert!(wasm[0]["s"]
        .as_str()
        .unwrap()
        .contains("\"schema\":\"carryover/1\""));
}
