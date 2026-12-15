//! `api/mapcascade` (`maproute`) gives the same text in the app (`rpc.rs` op `map`), in the engine `.wasm` (`tests/rotte_wasm_node.js`, `MZLAB_WASM_PKG`, run by
//! `tests/test_parita_rotte_app.py`) and in the CLI (`trace cascade`), on the synthetic run of `mzlab_core::ticbg_synth`: whole file, options, a region.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

// (the query of the route, the `--set` arguments of the CLI)
// A query with `fig=svg` is the figure: the CLI writes it with `--figure` and the file holds the route text as it is.
const CASES: [(&str, &[&str]); 5] = [
    ("", &[]),
    ("&n=5&bg=0", &["n=5", "bg=0"]),
    ("&n=3", &["n=3"]),
    (
        "&rt0=2&rt1=10&mz0=120&mz1=260&nrt=64&nmz=140&n=6",
        &[
            "rt0=2", "rt1=10", "mz0=120", "mz1=260", "nrt=64", "nmz=140", "n=6",
        ],
    ),
    ("&n=5&fig=svg", &["n=5"]),
];

/// The answers of the same plan from the wasm engine under node (only when `MZLAB_WASM_PKG` names the package).
fn wasm_answers(dir: &Path, file: &Path, plan: &[Value]) -> Option<Vec<Value>> {
    let pkg = std::env::var_os("MZLAB_WASM_PKG")?;
    let plan_file = dir.join("plan.json");
    std::fs::write(&plan_file, serde_json::to_string(plan).unwrap()).unwrap();
    let idx = dir.join("idx").join("cascata.mzML.mzidx");
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/rotte_wasm_node.js"))
        .args([Path::new(&pkg), &idx, file, &plan_file])
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let wasm: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(wasm.len(), plan.len());
    Some(wasm)
}

#[test]
fn the_cascade_is_the_same_in_the_app_the_wasm_and_the_cli() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cascata.mzML");
    std::fs::write(&file, mzlab_core::ticbg_synth::mzml(300, 1, false)).unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    let (fid, _) = st.pick(file.clone()).unwrap();
    for op in ["lr_put", "lr_index"] {
        st.rpc(op, &json!({"name": "cascata.mzML", "fid": fid}), &[])
            .unwrap();
    }
    let items = json!([{"slot": 0, "label": "", "full": true}]).to_string();
    let mut plan = vec![json!({"op": "idxopen", "slot": 0, "name": "cascata.mzML"})];
    for (q, _) in CASES {
        plan.push(json!({"op": "map", "path": "/api/mapcascade", "items": items, "query": format!("k=0&level=1{q}")}));
    }
    // the engine .wasm has no figure (size limit, core feature `cascade-figure`): its plan asks the plain answer for that case
    let mut wasm_plan = plan.clone();
    for step in &mut wasm_plan {
        if let Some(q) = step["query"].as_str().filter(|q| q.contains("fig=svg")) {
            step["query"] = json!(q.replace("&fig=svg", ""));
        }
    }
    let wasm = wasm_answers(dir.path(), &file, &wasm_plan);
    for (k, step) in plan.iter().enumerate() {
        let mut p = step.clone();
        p["fid"] = json!(fid);
        if k == 0 {
            // the app opens the index of the slot (the page's `idxopen`) before it answers a route
            st.rpc("idxopen", &p, &[]).unwrap();
            continue;
        }
        let Ok(Answer::Text(app)) = st.rpc("map", &p, &[]) else {
            panic!("step {k}: the app gave no text")
        };
        if k == 1 {
            let whole: Value = serde_json::from_str(&app).unwrap();
            assert!(!whole["channels"].as_array().unwrap().is_empty());
        }
        let fig = CASES[k - 1].0.contains("fig=svg");
        if let (Some(w), false) = (&wasm, fig) {
            assert_eq!(
                w[k]["s"].as_str(),
                Some(app.as_str()),
                "step {k}: app and wasm"
            );
        }
        let mut args: Vec<String> = vec![
            "trace".into(),
            "cascade".into(),
            file.to_string_lossy().into_owned(),
        ];
        for s in CASES[k - 1].1 {
            args.extend(["--set".to_string(), s.to_string()]);
        }
        if fig {
            assert!(
                app.starts_with("<svg") || app.starts_with("<?xml"),
                "{app:.60}"
            );
            let out = dir.path().join("cascade.svg");
            args.extend(["--figure".to_string(), out.to_string_lossy().into_owned()]);
            let cli = mzlab_cli::execute(&args);
            assert_eq!(cli.code, 0, "{}", cli.stderr);
            assert_eq!(
                std::fs::read(&out).unwrap(),
                app.as_bytes(),
                "step {k}: cli figure and app"
            );
            continue;
        }
        let cli = mzlab_cli::execute(&args);
        assert_eq!(cli.code, 0, "{}", cli.stderr);
        assert_eq!(
            String::from_utf8(cli.stdout).unwrap(),
            app + "\n",
            "step {k}: cli and app"
        );
    }
}
