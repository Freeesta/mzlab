//! The library match in the app (`rpc.rs` op `libmatch`), in the CLI (`spectrum match`) and in the site (`MatchSet.matchText` of the library `.wasm`): the same request over the same two
//! `.mzlib` files gives the same `libmatch/1` text everywhere. The `.wasm` leg runs when `MZLAB_LIBMATCH_WASM_PKG` names its package (`tests/test_libmatch_wasm.py`).
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use mzlab_lib::build::{build_in_memory, BuildOpts};
use mzlab_lib::spec::{Meta, Spectrum};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

const MZ: [f64; 6] = [61.1, 82.2, 103.3, 124.4, 155.5, 176.6];
const IT: [f64; 6] = [100.0, 400.0, 900.0, 300.0, 700.0, 200.0];

/// A library of one spectrum; the numbers are invented.
fn library(path: &Path, name: &str, key: &str, scale: f64) {
    let s = Spectrum {
        prec: 211.2,
        pol: 1,
        mz: MZ.to_vec(),
        it: IT.iter().map(|v| v * scale + 10.0).collect(),
        meta: Meta {
            name: name.into(),
            inchikey: key.into(),
            accession: format!("ACC-{name}"),
            adduct: "[M+H]+".into(),
            ..Meta::default()
        },
        rt: None,
        ri: None,
        ei: false,
    };
    std::fs::write(path, build_in_memory(&[s], BuildOpts::default()).unwrap().0).unwrap();
}

fn wasm(request: &Path, libs: &[PathBuf]) -> Option<serde_json::Value> {
    let pkg = std::env::var("MZLAB_LIBMATCH_WASM_PKG").ok()?;
    let out = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/libmatch_wasm_node.js"))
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
fn library_match_is_the_same_in_the_app_the_cli_and_the_wasm() {
    let dir = tempfile::tempdir().unwrap();
    let libs = [dir.path().join("one.mzlib"), dir.path().join("two.mzlib")];
    library(&libs[0], "one", "AAAAAAAAAAAAAA-AAAAAAAAAA-N", 1.0);
    library(&libs[1], "two", "AAAAAAAAAAAAAA-BBBBBBBBBB-N", 0.5);
    let request = json!({"prec": 211.2, "pol": 1, "mz": MZ, "it": IT, "tol": 10, "tol_unit": "ppm",
        "frag_da": 0.01, "top": 15, "names": ["one", "two"]})
    .to_string();
    let file = dir.path().join("request.json");
    std::fs::write(&file, &request).unwrap();

    let want = mzlab_lib::libmatch_req::match_files(&libs, &request).unwrap();
    let st = State::new();
    let app = match st
        .rpc("libmatch", &json!({"paths": libs, "request": request}), &[])
        .unwrap()
    {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    };
    assert_eq!(app, want);

    let doc = dir.path().join("spec.json");
    std::fs::write(
        &doc,
        json!({"mz": MZ, "it": IT, "prec": 211.2, "polarity": 1}).to_string(),
    )
    .unwrap();
    let mut a: Vec<String> = ["spectrum", "match", "--spectrum"]
        .iter()
        .map(|x| x.to_string())
        .collect();
    a.push(doc.to_string_lossy().into_owned());
    for l in &libs {
        a.extend(["--lib".to_string(), l.to_string_lossy().into_owned()]);
    }
    let o = mzlab_cli::execute(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    // the CLI names the libraries by file stem (the request above names them the same) and writes the same text
    assert_eq!(String::from_utf8(o.stdout).unwrap(), format!("{want}\n"));

    if let Some(w) = wasm(&file, &libs) {
        assert_eq!(w["s"].as_str(), Some(want.as_str()), "{w}");
    }
    let v: serde_json::Value = serde_json::from_str(&want).unwrap();
    // the same compound in both libraries: one compound, two spectra, the better first
    assert_eq!(v["compounds"].as_array().unwrap().len(), 1);
    assert_eq!(v["compounds"][0]["spectra"].as_array().unwrap().len(), 2);
}
