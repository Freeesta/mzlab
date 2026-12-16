//! The library find in the app (`rpc.rs` op `libfind`) and in the site (`Finder` of the library `.wasm`) give the bytes of `mzlab_lib::find::find_text`. The `.wasm` leg runs
//! when `MZLAB_LIBFIND_WASM_PKG` names its package (`tests/test_libfind_wasm.py`). The CLI side is compared with the same function in `lib_find_cmd_tests.rs`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;
use std::path::Path;
use std::process::Command;

// Invented compounds, not from any real library.
const A: &str = "BEGIN IONS\nTITLE=a1\nPEPMASS=200.1000\nNAME=Fictacin B\nADDUCT=[M+H]+\nFORMULA=C10H12N2O\nINCHIKEY=AAAAAAAAAAAAAA-BBBBBBBBBB-N\nIONMODE=Positive\nACCESSION=A-1\n50.0 10\n100.0 100\nEND IONS\n";
const B: &str = "BEGIN IONS\nTITLE=b1\nPEPMASS=200.1001\nNAME=fictacin b\nADDUCT=[M+H]+\nFORMULA=C10H12N2O\nINCHIKEY=AAAAAAAAAAAAAA-ZZZZZZZZZZ-N\nIONMODE=Positive\nACCESSION=B-1\n50.0 20\n100.0 90\nEND IONS\n";

fn wasm(request: &Path, libs: &[&str]) -> Option<serde_json::Value> {
    let pkg = std::env::var("MZLAB_LIBFIND_WASM_PKG").ok()?;
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/libfind_wasm_node.js"))
        .arg(&pkg)
        .arg(request)
        .args(libs)
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(serde_json::from_slice(&out.stdout).unwrap())
}

#[test]
fn library_find_is_the_same_in_the_app_and_the_wasm_as_in_the_native_rule() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a.mgf"), dir.path().join("b.mgf"));
    std::fs::write(&a, A).unwrap();
    std::fs::write(&b, B).unwrap();
    let (a, b) = (
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    );
    let st = State::new();
    // a name in both libraries (duplicate), a skeleton, an m/z, a formula and a miss
    for request in [
        r#"{"value":"fictacin"}"#,
        r#"{"value":"AAAAAAAAAAAAAA"}"#,
        r#"{"value":"200.1","by":"mz","ppm":20}"#,
        r#"{"value":"C10H12N2O"}"#,
        r#"{"value":"nothing"}"#,
    ] {
        let params = mzlab_lib::flowmatch::params_of_json(request).unwrap();
        let want =
            mzlab_lib::find::find_text(&params, &[(&a, A.as_bytes()), (&b, B.as_bytes())]).unwrap();
        let app = match st
            .rpc(
                "libfind",
                &json!({"request": request, "paths": [a, b]}),
                &[],
            )
            .unwrap()
        {
            Answer::Text(t) => t,
            Answer::Bytes(_) => panic!("bytes"),
        };
        assert_eq!(app, want, "app, request {request}");
        let file = dir.path().join("request.json");
        std::fs::write(&file, request).unwrap();
        if let Some(w) = wasm(&file, &[&a, &b]) {
            assert_eq!(
                w["s"].as_str(),
                Some(want.as_str()),
                "wasm, request {request}: {w}"
            );
        }
    }
}

#[test]
fn library_manifest_is_the_same_in_the_app_and_the_wasm_as_in_the_native_rule() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a.mgf"), dir.path().join("b.mgf"));
    std::fs::write(&a, A).unwrap();
    std::fs::write(&b, B).unwrap();
    let (a, b) = (
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    );
    let st = State::new();
    // the list of this machine, then the same list against another machine's (one library)
    let other = mzlab_lib::manifest::manifest_named(&[(&a, A.as_bytes())], None).unwrap();
    for against in ["", other.as_str()] {
        let want = mzlab_lib::manifest::manifest_named(
            &[(&a, A.as_bytes()), (&b, B.as_bytes())],
            Some(against).filter(|x| !x.is_empty()),
        )
        .unwrap();
        let app = match st
            .rpc(
                "libmanifest",
                &json!({"paths": [a, b], "against": against}),
                &[],
            )
            .unwrap()
        {
            Answer::Text(t) => t,
            Answer::Bytes(_) => panic!("bytes"),
        };
        assert_eq!(app, want, "app, against {against:?}");
        let file = dir.path().join("request.json");
        std::fs::write(
            &file,
            json!({"manifest": true, "against": against}).to_string(),
        )
        .unwrap();
        if let Some(w) = wasm(&file, &[&a, &b]) {
            assert_eq!(
                w["s"].as_str(),
                Some(want.as_str()),
                "wasm, against {against:?}: {w}"
            );
        }
    }
}
