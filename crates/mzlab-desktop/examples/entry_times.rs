//! Times `lr_entry` of a maker's file in the app, the call that fills the row of the list once the index is built (APP-OPEN-ENTRY). The file is
//! registered as a native sample (`natsamples`, `lr_put` with `nat`), indexed (`lr_index`), then `lr_entry` runs on the same engine as in the app,
//! then again (warm). `cargo run --release -p mzlab-desktop --example entry_times -- FILE.raw`; numbers in `docs/agenti/measurements-speed-raw.md`.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::time::Instant;

fn text(a: Answer) -> String {
    match a {
        Answer::Text(t) => t,
        Answer::Bytes(b) => format!("{} bytes", b.len()),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("FILE");
    let name = std::path::Path::new(&path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .expect("name");
    let dir = tempfile::tempdir().expect("tmp");
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).expect("idx");
    let (fid, _) = st.pick(path.clone().into()).expect("pick");
    let r = |op: &str, p: Value| st.rpc(op, &p, &[]).map(text).expect(op);
    let members = json!([{"name": name, "fid": fid}]);
    r("natsamples", json!({"members": members}));
    let nat = json!({"key": "k", "c": 0, "id": 0, "centroid": false, "members": members});
    r("lr_put", json!({"name": name, "nat": nat}));
    let t = Instant::now();
    r("lr_index", json!({"name": name}));
    println!("lr_index        {:.3} s", t.elapsed().as_secs_f64());
    let mut first = String::new();
    for pass in ["lr_entry", "lr_entry again"] {
        let t = Instant::now();
        let e = r("lr_entry", json!({"name": name}));
        println!(
            "{pass:<15} {:.3} s  {} B",
            t.elapsed().as_secs_f64(),
            e.len()
        );
        if first.is_empty() {
            first = e;
        } else {
            assert_eq!(first, e, "the same entry");
        }
    }
    if std::env::args().any(|a| a == "--print") {
        println!("{first}");
    }
}
