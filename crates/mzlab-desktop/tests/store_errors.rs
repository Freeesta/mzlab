//! The store of the app reports a failed write and never replaces a damaged `kv.json` or `molecules.json` with an empty one.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::json;

fn key(e: &mzlab_core::Error) -> &'static str {
    e.key
}

fn state(dir: &std::path::Path) -> State {
    let st = State::new();
    st.set_data_folder(dir.to_path_buf());
    st
}

#[test]
fn a_data_folder_that_cannot_be_made_is_a_write_error() {
    let d = tempfile::tempdir().unwrap();
    let blocker = d.path().join("blocker");
    std::fs::write(&blocker, b"a regular file").unwrap();
    let st = state(&blocker.join("data")); // the folder would have to live under a regular file
    let e = st
        .rpc("lr_kv_set", &json!({"key": "notebook", "value": "{}"}), &[])
        .err()
        .expect("an error");
    assert_eq!(key(&e), "err.store.write");
    let m = st
        .rpc(
            "lr_molecules_archive",
            &json!({"mop": "write", "body": "{\"schema\":\"molecules/1\",\"molecules\":[]}"}),
            &[],
        )
        .err()
        .expect("an error");
    assert_eq!(key(&m), "err.store.write");
}

#[test]
fn a_damaged_kv_json_is_set_aside_and_the_old_bytes_stay_recoverable() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("kv.json"), b"{").unwrap();
    let st = state(d.path());
    let set = |k: &str| st.rpc("lr_kv_set", &json!({"key": k, "value": "v"}), &[]);
    let e = set("a").err().expect("an error");
    assert_eq!(key(&e), "err.store.damaged", "the user is told");
    assert_eq!(
        std::fs::read(d.path().join("kv.json.bad")).unwrap(),
        b"{",
        "the old bytes are kept"
    );
    assert!(set("a").is_ok(), "and only once");
    assert_eq!(
        std::fs::read(d.path().join("kv.json.bad")).unwrap(),
        b"{",
        "the saved copy is not overwritten by the new file"
    );
    // a second damage never overwrites the first set-aside copy
    std::fs::write(d.path().join("kv.json"), b"[").unwrap();
    let st2 = state(d.path());
    assert_eq!(
        key(&st2
            .rpc("lr_kv_set", &json!({"key": "b", "value": "v"}), &[])
            .err()
            .expect("an error")),
        "err.store.damaged"
    );
    assert_eq!(std::fs::read(d.path().join("kv.json.bad")).unwrap(), b"{");
    assert_eq!(std::fs::read(d.path().join("kv.json.bad.1")).unwrap(), b"[");
}

#[test]
fn a_read_error_of_molecules_json_is_not_an_empty_document() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("molecules.json")).unwrap(); // exists, cannot be read as a file
    let st = state(d.path());
    let read = || {
        st.rpc(
            "lr_molecules_archive",
            &json!({"mop": "read", "body": ""}),
            &[],
        )
    };
    assert_eq!(key(&read().err().expect("an error")), "err.store.read");
    std::fs::remove_dir(d.path().join("molecules.json")).unwrap();
    std::fs::write(d.path().join("molecules.json"), b"{not json").unwrap();
    assert_eq!(key(&read().err().expect("an error")), "err.store.damaged");
    assert_eq!(
        std::fs::read(d.path().join("molecules.json.bad")).unwrap(),
        b"{not json"
    );
    match read().unwrap() {
        Answer::Text(t) => assert!(
            t.contains("\"molecules\":[]"),
            "once told, the next read is the empty document: {t}"
        ),
        Answer::Bytes(_) => panic!("bytes"),
    }
}

/// Registers the example mzML as `a.mzML` in a state whose data folder is `dir`.
fn put_example(st: &State) -> Result<Answer, mzlab_core::Error> {
    let ex = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../mzlab/web/esempi/FullScan-10min.mzML");
    let (id, _) = st.pick(ex).unwrap();
    st.rpc("lr_put", &json!({"name": "a.mzML", "fid": id}), &[])
}

#[test]
fn a_damaged_files_json_is_set_aside_and_the_old_bytes_stay_recoverable() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("files.json"), b"{").unwrap();
    let st = state(d.path());
    assert_eq!(
        key(&put_example(&st).err().expect("an error")),
        "err.store.damaged",
        "the user is told"
    );
    assert_eq!(
        std::fs::read(d.path().join("files.json.bad")).unwrap(),
        b"{",
        "the old bytes are kept"
    );
    assert!(put_example(&st).is_ok(), "and only once");
    assert_eq!(
        std::fs::read(d.path().join("files.json.bad")).unwrap(),
        b"{",
        "the new file does not overwrite the set-aside copy"
    );
    assert!(std::fs::read_to_string(d.path().join("files.json"))
        .unwrap()
        .contains("a.mzML"));
}

#[test]
fn a_read_error_of_files_json_blocks_the_writes_instead_of_replacing_it() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("files.json")).unwrap(); // exists, cannot be read as a file
    let st = state(d.path());
    assert_eq!(
        key(&put_example(&st).err().expect("an error")),
        "err.store.read"
    );
    assert!(d.path().join("files.json").is_dir(), "nothing replaced it");
}

#[test]
fn the_file_list_operations_answer_a_refused_write() {
    let d = tempfile::tempdir().unwrap();
    let st = state(d.path());
    put_example(&st).unwrap();
    std::fs::create_dir(d.path().join("files.json.part")).unwrap(); // the temp file of the next write cannot be created
    assert_eq!(
        key(&st
            .rpc("lr_remove", &json!({"name": "a.mzML"}), &[])
            .err()
            .expect("an error")),
        "err.store.write"
    );
    for p in [
        json!({}),
        json!({"scope": "files", "drop": {"kv": [], "notebook": []}}),
    ] {
        assert_eq!(
            key(&st.rpc("lr_clear", &p, &[]).err().expect("an error")),
            "err.store.write"
        );
    }
}
