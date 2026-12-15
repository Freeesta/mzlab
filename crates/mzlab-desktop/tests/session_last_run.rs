//! The last session (`session_last.rs`): a cold start (`lr_clear` with `keep`) writes the files of the run that ends to `last-session.json`; a run that held no file leaves
//! it as it is; a full reset (no `keep`) writes nothing.
use mzlab_desktop::session_last::Last;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;

fn state(data: &Path) -> State {
    let st = State::new();
    st.set_data_folder(data.join("app"));
    st.set_index_folder(data.join("idx")).unwrap();
    st
}

fn rpc(st: &State, op: &str, p: Value) {
    st.rpc(op, &p, &[]).unwrap();
}

fn add(st: &State, dir: &Path, name: &str) {
    let file = dir.join(name);
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mzlab/web/esempi/FullScan-10min.mzML"),
        &file,
    )
    .unwrap();
    let (id, _) = st.pick(file).unwrap();
    rpc(st, "lr_put", json!({"name": name, "fid": id}));
}

#[test]
fn a_cold_start_keeps_the_files_of_the_run_in_order() {
    let data = tempfile::tempdir().unwrap();
    let app = data.path().join("app");
    let st = state(data.path());
    add(&st, data.path(), "b.mzML");
    add(&st, data.path(), "a.mzML");
    rpc(&st, "lr_clear", json!({"scope": "files"}));
    assert!(
        Last::load(&app).paths.is_empty(),
        "a reset of the files is not a cold start"
    );
    add(&st, data.path(), "b.mzML");
    add(&st, data.path(), "a.mzML");
    rpc(&st, "lr_clear", json!({"keep": true}));
    let names: Vec<_> = Last::load(&app)
        .paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["b.mzML", "a.mzML"], "the order of registration");
    // the next run opens nothing: its cold start leaves the session as it was
    let st2 = state(data.path());
    rpc(&st2, "lr_clear", json!({"keep": true}));
    assert_eq!(Last::load(&app).paths.len(), 2);
}

#[test]
fn the_order_survives_a_restart_and_a_full_reset_forgets_the_session() {
    let data = tempfile::tempdir().unwrap();
    let app = data.path().join("app");
    let st = state(data.path());
    add(&st, data.path(), "z.mzML");
    add(&st, data.path(), "a.mzML");
    // a new run reads the files of the old one: registration order, not name order
    let st2 = state(data.path());
    rpc(&st2, "lr_clear", json!({"keep": true}));
    let names: Vec<_> = Last::load(&app)
        .paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["z.mzML", "a.mzML"]);
    rpc(&st2, "lr_clear", json!({}));
    assert!(
        Last::load(&app).paths.is_empty(),
        "full reset retires the snapshot"
    );
}
