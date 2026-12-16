//! `file sequence` in the app (op `sequence`, `rpc_sequence.rs`) gives the bytes of `mzlab-cli file sequence` for the same `.sld`; the wasm leg is `tests/test_sequence_wasm.py`.
use base64::Engine;
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

fn synthetic() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../mzlab-cli/tests/data/sequence/synthetic-v66.sld")
}

#[test]
fn the_app_gives_the_bytes_of_file_sequence() {
    let want = {
        let o = mzlab_cli::execute(&[
            "file".into(),
            "sequence".into(),
            synthetic().to_string_lossy().into_owned(),
        ]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        String::from_utf8(o.stdout).unwrap()
    };
    let st = State::new();
    st.set_data_folder(tempfile::tempdir().unwrap().keep().join("app"));
    let data =
        base64::engine::general_purpose::STANDARD.encode(std::fs::read(synthetic()).unwrap());
    let got = match st
        .rpc(
            "sequence",
            &json!({ "name": "synthetic-v66.sld", "data": data }),
            &[],
        )
        .unwrap()
    {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    };
    assert_eq!(got + "\n", want);
    assert!(want.contains("\"vial\""), "{want}");
}

#[test]
fn a_file_that_is_not_a_sequence_is_the_engine_error() {
    let dir = tempfile::tempdir().unwrap();
    let junk = dir.path().join("x.sld");
    std::fs::write(&junk, b"not a sequence").unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    let data = base64::engine::general_purpose::STANDARD.encode(std::fs::read(&junk).unwrap());
    let Err(e) = st.rpc("sequence", &json!({ "name": "x.sld", "data": data }), &[]) else {
        panic!("a junk file must fail")
    };
    assert_eq!(e.key, "err.file.notSld");
    // data that is not base64 is the same error, not a panic
    assert!(st
        .rpc("sequence", &json!({ "name": "x.sld", "data": "%%" }), &[])
        .is_err());
}
