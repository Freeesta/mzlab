//! Indexes kept between runs (`kept.rs`): a cold start (`lr_clear` with `keep`) keeps the index of an mzML, the next `lr_index` of the same file takes
//! it back without building and answers as a fresh build does; a changed file is built again; a full reset and `lr_kept` empty the folder; the cap
//! removes the least recently used.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::Path;

fn text(a: Answer) -> String {
    match a {
        Answer::Text(t) => t,
        Answer::Bytes(_) => panic!("bytes"),
    }
}

fn state(data: &Path) -> State {
    let st = State::new();
    st.set_data_folder(data.join("app"));
    st.set_index_folder(data.join("idx")).unwrap();
    st
}

fn rpc(st: &State, op: &str, p: Value) -> Value {
    serde_json::from_str(&text(st.rpc(op, &p, &[]).unwrap())).unwrap()
}

/// Registers and indexes `file` as `name`; answers the `lr_index` answer and the TIC route of the open index.
fn open(st: &State, file: &Path, name: &str) -> (Value, String) {
    let (id, _) = st.pick(file.to_path_buf()).unwrap();
    rpc(st, "lr_put", json!({"name": name, "fid": id}));
    let ix = rpc(st, "lr_index", json!({"name": name}));
    rpc(st, "idxopen", json!({"slot": 0, "name": name}));
    let q = json!({"slot": 0, "path": "/api/chrom", "query": "?k=0&kind=tic&level=1"});
    (ix, text(st.rpc("route", &q, &[]).unwrap()))
}

fn example(n: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../mzlab/web/esempi")
        .join(n)
}

#[test]
fn a_cold_start_keeps_the_index_and_the_same_file_takes_it_back() {
    let data = tempfile::tempdir().unwrap();
    let name = "FullScan-10min.mzML";
    let file = data.path().join(name);
    std::fs::copy(example(name), &file).unwrap();
    let (built, tic) = open(&state(data.path()), &file, name);
    assert!(built["kept"].is_null(), "the first opening builds: {built}");
    let index = data.path().join("idx").join(format!("{name}.mzidx"));
    let bytes = std::fs::read(&index).unwrap();

    // a new run: the page's cold start empties the session and keeps the index
    let st = state(data.path());
    assert_eq!(
        rpc(&st, "lr_clear", json!({"keep": true})),
        json!({"kept": 1})
    );
    assert_eq!(text(st.rpc("lr_boot", &json!({}), &[]).unwrap()), "[]");
    assert!(!index.exists(), "no index is left beside the session's");
    assert_eq!(rpc(&st, "lr_kept", json!({}))["n"], 1);
    let (again, tic2) = open(&st, &file, name);
    assert_eq!(again["kept"], true, "{again}");
    assert_eq!(
        (&again["missing"], &again["cause"]),
        (&built["missing"], &built["cause"])
    );
    assert_eq!(
        std::fs::read(&index).unwrap(),
        bytes,
        "the index of the first run, byte for byte"
    );
    assert_eq!(tic2, tic, "the same answers with a kept index");
    assert_eq!(
        rpc(&st, "lr_kept", json!({}))["n"],
        0,
        "taken back, not copied"
    );

    // the file changes (same name, other bytes): the kept index is not its own and is built again
    let st = state(data.path());
    rpc(&st, "lr_clear", json!({"keep": true}));
    std::fs::copy(example("FullScan-30min.mzML"), &file).unwrap();
    let (other, tic3) = open(&st, &file, name);
    assert!(other["kept"].is_null(), "{other}");
    assert_ne!(tic3, tic);
    assert_eq!(
        rpc(&st, "lr_kept", json!({}))["n"],
        0,
        "the index of the old bytes is gone"
    );
}

#[test]
fn a_full_reset_and_the_settings_button_empty_the_kept_indexes() {
    let data = tempfile::tempdir().unwrap();
    let name = "FullScan-10min.mzML";
    for full_reset in [true, false] {
        open(&state(data.path()), &example(name), name);
        let st = state(data.path());
        rpc(&st, "lr_clear", json!({"keep": true}));
        let held = rpc(&st, "lr_kept", json!({}));
        assert!(
            held["n"] == 1
                && held["bytes"].as_u64().unwrap() > 1000
                && held["cap"] == mzlab_desktop::kept::KEPT_CAP,
            "{held}"
        );
        if full_reset {
            assert_eq!(rpc(&st, "lr_clear", json!({})), json!({}));
            assert_eq!(rpc(&st, "lr_kept", json!({}))["n"], 0);
        } else {
            rpc(
                &st,
                "lr_clear",
                json!({"scope": "files", "drop": {"kv": [], "notebook": []}}),
            );
            assert_eq!(
                rpc(&st, "lr_kept", json!({}))["n"],
                1,
                "«Files» leaves the cache"
            );
            assert_eq!(rpc(&st, "lr_kept", json!({"clear": true}))["n"], 0);
        }
        let (ix, _) = open(&st, &example(name), name);
        assert!(ix["kept"].is_null(), "nothing kept, so it builds: {ix}");
    }
}

#[test]
fn an_index_of_another_engine_is_not_taken_back() {
    let data = tempfile::tempdir().unwrap();
    let name = "FullScan-10min.mzML";
    open(&state(data.path()), &example(name), name);
    let st = state(data.path());
    rpc(&st, "lr_clear", json!({"keep": true}));
    let note = data.path().join("idx-kept").join(format!("{name}.keep"));
    let old = std::fs::read_to_string(&note).unwrap();
    std::fs::write(&note, old.replacen("f", "f9", 1)).unwrap();
    let (ix, _) = open(&st, &example(name), name);
    assert!(ix["kept"].is_null(), "{ix}");
}
