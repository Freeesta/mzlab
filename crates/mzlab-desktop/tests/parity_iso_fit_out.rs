//! The other answers of `ion fit` in the app, the CLI and the site: the `.xlsx` workbook (`format` `xlsx`, bytes from the app's rpc op `isofit`,
//! `mzlab-cli ion fit` and `iso_fit_bytes` of the library `.wasm`), the SVG figure (`format` `svg`) and a batch of formulas and spectra
//! (`iso-fit-batch/1`, also as CSV) are the bytes of `mzlab_core::isofit_json::fit_bytes`. The `.wasm` leg runs when `MZLAB_ISOFIT_WASM_PKG` names
//! its package (`tests/test_iso_fit_wasm.py`). Formulas and points are invented.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;
use std::path::Path;
use std::process::Command;

fn bytes(a: Answer) -> Vec<u8> {
    match a {
        Answer::Text(t) => t.into_bytes(),
        Answer::Bytes(b) => b,
    }
}

/// The `.wasm` through Node: `{s}` text, `{b}` the workbook in hex, or `{e}`.
fn wasm(dir: &Path, req: &str) -> Option<serde_json::Value> {
    let pkg = std::env::var("MZLAB_ISOFIT_WASM_PKG").ok()?;
    let p = dir.join("request.json");
    std::fs::write(&p, req).unwrap();
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/isofit_wasm_node.js"))
        .args([Path::new(&pkg), &p])
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(serde_json::from_slice(&out.stdout).unwrap())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

const PTS: &str = "[[247.04,900],[248.04,105],[249.04,585],[250.04,68],[251.03,97],[252.6,40]]";

#[test]
fn workbook_figure_and_batch_match_across_app_cli_and_wasm() {
    let dir = tempfile::tempdir().unwrap();
    let st = State::new();
    let spec = dir.path().join("spectrum.json");
    std::fs::write(
        &spec,
        format!("{{\"schema\":\"spectrum/1\",\"points\":{PTS}}}"),
    )
    .unwrap();
    let spec = spec.to_string_lossy().into_owned();
    for (members, sets) in [
        (
            ",\"format\":\"xlsx\",\"label\":\"run 1\"",
            "format=xlsx,label=run 1",
        ),
        (
            ",\"format\":\"svg\",\"label\":\"run 1\"",
            "format=svg,label=run 1",
        ),
        (
            ",\"format\":\"svg\",\"mode\":\"hr\",\"tol_ppm\":30",
            "format=svg,mode=hr,tol_ppm=30",
        ),
        (
            ",\"formula\":\"C10H12Cl2N2O;C10H10Cl2N2O\",\"format\":\"csv\"",
            "formula=C10H12Cl2N2O;C10H10Cl2N2O,format=csv",
        ),
        (
            ",\"formula\":\"C10H12Cl2N2O;C10H10Cl2N2O\"",
            "formula=C10H12Cl2N2O;C10H10Cl2N2O",
        ),
    ] {
        let req = format!(
            "{{\"formula\":\"C10H12Cl2N2O\",\"adduct\":\"[M+H]+\",\"points\":{PTS}{members}}}"
        );
        let want = mzlab_core::isofit_json::fit_bytes(&req).unwrap();
        let app = bytes(st.rpc("isofit", &json!({"request": req}), &[]).unwrap());
        assert_eq!(app, want, "{members}");
        let a: Vec<String> = [
            "ion",
            "fit",
            &spec,
            "--set",
            "formula=C10H12Cl2N2O,adduct=[M+H]+",
            "--set",
            sets,
        ]
        .map(String::from)
        .to_vec();
        let o = mzlab_cli::execute(&a);
        assert_eq!(o.code, 0, "{}", o.stderr);
        // the JSON documents end with a line feed on stdout, as every document of the CLI
        let cli = if want.first() == Some(&b'{') {
            [want.clone(), b"\n".to_vec()].concat()
        } else {
            want.clone()
        };
        assert_eq!(o.stdout, cli, "{members}");
        if let Some(w) = wasm(dir.path(), &req) {
            match w["b"].as_str() {
                Some(h) => assert_eq!(h, hex(&want), "{members}"),
                None => assert_eq!(
                    w["s"].as_str().map(str::as_bytes),
                    Some(&want[..]),
                    "{members}: {w}"
                ),
            }
        }
    }
}
