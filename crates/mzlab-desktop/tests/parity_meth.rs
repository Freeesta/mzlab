//! METH-MEM-PARITY, the app leg: «Download .mzML» (`nat2mzml`) of a synthetic Thermo `.meth` (Fusion summary, `tools/meth_sintetico.py`) writes the bytes of
//! `mzlab-cli file convert`; the site's `.wasm` leg is `tests/test_lettori_parita.py`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;

/// The `ms` section of the `method/1` of the synthetic file, fixed: a change of `summary.rs` that alters its bytes must fail here, not only move the three surfaces together.
const MS: &str = r#""ms":{"settings":[{"id":"method_duration","label":"Method Duration (min)","values":[30],"unit":"min"},{"id":"use_lock_masses","label":"Use Lock Masses","value":"Off"},{"id":"stepped_energies","label":"Stepped Energies","values":[20,35,60]}],"periods":[{"experiments":[{"index":1,"type":"MasterScan","ms_level":1,"mz":[150,800],"resolution":60000,"polarity":"Positive","parameters":[{"id":"MSn Level","value":1},{"id":"Orbitrap Resolution","value":60000},{"id":"Maximum Injection Time","value":100,"unit":"ms"}]},{"index":2,"type":"ddMSnScan","ms_level":2,"resolution":22500,"isolation_mz":1.5,"nce":[20,35,60],"parameters":[{"id":"MSn Level","value":2},{"id":"Isolation Window","value":1.5,"unit":"m/z"},{"id":"Orbitrap Resolution","value":22500}]}]}]}"#;

#[test]
fn the_download_of_a_meth_is_the_mzml_of_the_cli() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("ref/fusion.meth");
    let made = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/meth_sintetico.py"))
        .arg(&src)
        .output()
        .expect("python3 writes the synthetic .meth");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let out = dir.path().join("cli");
    let args: Vec<String> = [
        "file",
        "convert",
        &src.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--workers",
        "1",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let o = mzlab_cli::execute(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let want = std::fs::read(out.join("fusion.mzML")).unwrap();

    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    let (fid, _) = st.pick(src.clone()).unwrap();
    let nat = json!({ "key": "k", "c": 0, "id": 0, "centroid": false,
        "members": [{ "name": "fusion.meth", "fid": fid }] });
    st.rpc("lr_put", &json!({ "name": "nat", "nat": nat }), &[])
        .unwrap();
    let a: Value = match st
        .rpc("nat2mzml", &json!({ "name": "nat", "pid": 77 }), &[])
        .unwrap()
    {
        Answer::Text(t) => serde_json::from_str(&t).unwrap(),
        Answer::Bytes(_) => panic!("bytes"),
    };
    let got =
        std::fs::read(std::env::temp_dir().join(format!("mzlab-{}-n77.mzML", std::process::id())))
            .unwrap();
    assert!(a["size"].as_u64().unwrap() > 0);
    if got != want {
        let (g, w) = (
            String::from_utf8_lossy(&got),
            String::from_utf8_lossy(&want),
        );
        let i = g
            .bytes()
            .zip(w.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(0);
        panic!(
            "differ at {i}: app {:?} cli {:?} ({} vs {})",
            &g[i.saturating_sub(80)..(i + 120).min(g.len())],
            &w[i.saturating_sub(80)..(i + 120).min(w.len())],
            g.len(),
            w.len()
        );
    }
    let text = String::from_utf8_lossy(&want).replace("&quot;", "\"");
    assert!(text.contains("thermo-meth"));
    assert!(
        text.contains(MS),
        "the ms section of method/1 changed: {text}"
    );
}
