//! The threads of the index pool follow the cores (`budget_auto::native_threads`); the index bytes of the same files are identical whether the pool has
//! 1, 4 or 8 threads, with all the files opened at the same time.
use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn rpc(st: &State, op: &str, p: Value) -> Value {
    match st.rpc(op, &p, &[]).unwrap() {
        Answer::Text(t) => serde_json::from_str(&t).unwrap(),
        Answer::Bytes(_) => panic!("bytes"),
    }
}

fn example(n: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../mzlab/web/esempi")
        .join(n)
}

/// Indexes `copies` of one example together on a pool of `threads`; answers every index file's bytes in name order.
fn run(root: &Path, threads: usize, copies: usize) -> Vec<Vec<u8>> {
    let name = "FullScan-10min.mzML";
    let st = State::new();
    st.set_data_folder(root.join(format!("app{threads}")));
    let idx = root.join(format!("idx{threads}"));
    st.set_index_folder_threads(idx.clone(), threads).unwrap();
    let names: Vec<String> = (0..copies).map(|i| format!("s{i:02}.mzML")).collect();
    for n in &names {
        let f = root.join(n);
        if !f.exists() {
            std::fs::copy(example(name), &f).unwrap();
        }
    }
    std::thread::scope(|s| {
        for n in &names {
            let st = &st;
            let f = root.join(n);
            s.spawn(move || {
                let (id, _) = st.pick(f).unwrap();
                rpc(st, "lr_put", json!({"name": n, "fid": id}));
                rpc(st, "lr_index", json!({"name": n}));
            });
        }
    });
    names
        .iter()
        .map(|n| std::fs::read(idx.join(format!("{n}.mzidx"))).unwrap())
        .collect()
}

#[test]
fn the_index_bytes_do_not_depend_on_the_threads_of_the_pool() {
    let d = tempfile::tempdir().unwrap();
    let one = run(d.path(), 1, 12);
    assert!(one.iter().all(|b| !b.is_empty()));
    for t in [4, 8] {
        assert!(
            run(d.path(), t, 12) == one,
            "{t} threads give other index bytes than 1"
        );
    }
}
