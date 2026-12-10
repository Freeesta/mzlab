//! `natxic` in the app (`nat_xic.rs`): the XIC of a sample of a maker's file read from its scans before its index exists is, byte for byte, what
//! `idxxicbin` answers once the index is built; a file that is not a maker's sample, or one whose index is built, answers no bytes.
#[path = "../../mzlab-core/tests/agilent_synth/mod.rs"]
mod agilent_synth;
#[path = "../../mzlab-lettori/tests/common/thermo.rs"]
mod thermo;

use mzlab_desktop::rpc::Answer;
use mzlab_desktop::State;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn state(data: &Path) -> State {
    let st = State::new();
    st.set_data_folder(data.join("app"));
    st.set_index_folder(data.join("idx")).unwrap();
    st
}

fn bytes(st: &State, op: &str, p: Value) -> Vec<u8> {
    match st.rpc(op, &p, &[]).unwrap() {
        Answer::Bytes(b) => b,
        Answer::Text(t) => panic!("{op}: text {t:.200}"),
    }
}

fn doubles(b: &[u8]) -> Vec<f64> {
    b.chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

/// The whole trace of the question, asked again until it is done: every answer on the way is a prefix of the last.
fn from_scans(st: &State, ask: &Value) -> Vec<u8> {
    let mut before: Vec<f64> = Vec::new();
    for _ in 0..2000 {
        let b = bytes(st, "natxic", ask.clone());
        let v = doubles(&b);
        let n = v[3] as usize;
        assert_eq!(v.len(), 4 + 2 * n);
        let (rt, old) = (&v[4..4 + n], before.len() / 2);
        assert!(old <= n);
        assert_eq!(&before[..old], &rt[..old], "the times read before stay");
        assert_eq!(
            &before[old..],
            &v[4 + n..4 + n + old],
            "the sums read before stay"
        );
        before = [rt, &v[4 + n..]].concat();
        if v[0] == 1.0 {
            assert_eq!(v[1], v[2], "done means every scan");
            return b[32..].to_vec();
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("natxic never finished");
}

fn check(dir: &Path, members: Vec<(String, PathBuf)>, windows: &[(f64, f64)]) {
    let st = state(dir);
    let list: Vec<Value> = members
        .iter()
        .map(|(n, p)| json!({"name": n, "fid": st.pick(p.clone()).unwrap().0}))
        .collect();
    let nat = json!({"key": "k", "c": 0, "id": 1, "centroid": false, "members": list});
    st.rpc("lr_put", &json!({"name": "x.mzML", "nat": nat}), &[])
        .unwrap();
    let mut early = Vec::new();
    for level in [1u8, 2] {
        for &(mz, tol) in windows {
            let ask = json!({"name": "x.mzML", "mz": mz, "tol": tol, "level": level});
            early.push((level, mz, tol, from_scans(&st, &ask)));
        }
    }
    st.rpc("lr_index", &json!({"name": "x.mzML"}), &[]).unwrap();
    // with the index in place the scans are no longer read: the page asks the index
    assert!(bytes(
        &st,
        "natxic",
        json!({"name": "x.mzML", "mz": 100.0, "tol": 0.5, "level": 1})
    )
    .is_empty());
    st.rpc("idxopen", &json!({"slot": 0, "name": "x.mzML"}), &[])
        .unwrap();
    let mut points = 0;
    for (level, mz, tol, got) in early {
        let want = bytes(
            &st,
            "idxxicbin",
            json!({"slot": 0, "level": level, "mz": mz, "tol": tol}),
        );
        assert_eq!(got, want, "level {level}, {mz} +- {tol}");
        points += want.len() / 16;
    }
    assert!(points > 0, "no scan compared");
}

#[test]
fn the_trace_before_the_index_is_the_trace_of_the_index() {
    let dir = tempfile::tempdir().unwrap();
    let raw = dir.path().join("x.raw");
    std::fs::write(&raw, thermo::Raw::tsq(63, 40).bytes()).unwrap();
    let windows: Vec<(f64, f64)> = (0..30)
        .map(|k| (40.0 + f64::from(k) * 23.7, [0.3, 5.0, 60.0][k as usize % 3]))
        .collect();
    check(
        &dir.path().join("raw"),
        vec![("x.raw".into(), raw)],
        &windows,
    );

    let d = dir.path().join("x.D/AcqData");
    std::fs::create_dir_all(&d).unwrap();
    let (idx, peak) = agilent_synth::encode(&agilent_synth::sample());
    std::fs::write(d.join("MSScan.bin"), idx).unwrap();
    std::fs::write(d.join("MSPeak.bin"), peak).unwrap();
    let members = ["MSScan.bin", "MSPeak.bin"]
        .map(|n| (format!("x.D/AcqData/{n}"), d.join(n)))
        .to_vec();
    check(&dir.path().join("d"), members, &windows);
}

#[test]
fn a_file_that_is_not_a_makers_sample_answers_no_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let st = state(dir.path());
    assert!(bytes(
        &st,
        "natxic",
        json!({"name": "absent.mzML", "mz": 100.0, "tol": 0.5, "level": 1})
    )
    .is_empty());
    assert!(st
        .rpc("natxic", &json!({"name": "absent.mzML", "tol": 0.5}), &[])
        .is_err());
}
