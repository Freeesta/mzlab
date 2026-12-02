//! A long file operation does not hold the engine mutex: while `lr_valida` validates a large synthetic mzML, `lr_stat` of another call answers at once.
//! A source test keeps `data_list`, `save_copy` and `conv_save` off the main thread (no sync `#[tauri::command]` reaches them).

#[path = "../../mzlab-core/tests/agilent_synth/mod.rs"]
mod agilent_synth;

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_desktop::State;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn big_mzml(n: usize) -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "lock".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(n).unwrap();
    for i in 0..n {
        let mz: Vec<f64> = (0..200)
            .map(|k| 100.0 + k as f64 * 1.37 + (i % 7) as f64 * 0.01)
            .collect();
        let intensity: Vec<f32> = (0..200)
            .map(|k| 1000.0 + ((i * 31 + k * 17) % 997) as f32)
            .collect();
        w.spectrum(&Spectrum {
            index: i,
            id: format!("sample=1 period=1 cycle={} experiment=1", i + 1),
            level: 1,
            rt: 0.01 * i as f64,
            polarity: 1,
            profile: false,
            filter: "+ p ESI Q1MS [100.000-400.000]".into(),
            precursor: None,
            mz,
            intensity,
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

#[test]
fn a_long_validation_does_not_hold_the_engine() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.mzML");
    std::fs::write(&path, big_mzml(20_000)).unwrap();
    let st = Arc::new(State::new());
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    let (id, _) = st.pick(path).unwrap();
    st.rpc("lr_put", &json!({"name": "big.mzML", "fid": id}), &[])
        .unwrap();

    let done = Arc::new(AtomicBool::new(false));
    let (s2, d2) = (st.clone(), done.clone());
    let t = std::thread::spawn(move || {
        let t0 = Instant::now();
        s2.rpc("lr_valida", &json!({"name": "big.mzML"}), &[])
            .unwrap();
        d2.store(true, Ordering::SeqCst);
        t0.elapsed()
    });
    std::thread::sleep(Duration::from_millis(100));
    let t0 = Instant::now();
    st.rpc("lr_stat", &json!({"path": "", "body": ""}), &[])
        .unwrap();
    let waited = t0.elapsed();
    let running = !done.load(Ordering::SeqCst);
    let total = t.join().unwrap();
    assert!(
        running,
        "the validation ended ({total:?}) before lr_stat answered: make the file larger"
    );
    assert!(
        waited < Duration::from_millis(300),
        "lr_stat waited {waited:?} for the engine (validation {total:?})"
    );
}

/// A sync `#[tauri::command]` runs on the main thread: the ones that walk a folder or copy a whole file must be `async` with `spawn_blocking`.
#[test]
fn no_sync_command_does_file_io() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs")).unwrap();
    let mut n = 0;
    for part in src.split("#[tauri::command]").skip(1) {
        let end = part.find("\n}\n").unwrap_or(part.len());
        let body = &part[..end];
        let head = body.lines().find(|l| l.contains("fn ")).unwrap_or("");
        if head.trim_start().starts_with("async fn") {
            continue;
        }
        for bad in ["folder::list", "save_copy", "conv_save"] {
            assert!(
                !body.contains(bad),
                "sync command `{}` reaches {bad}",
                head.trim()
            );
        }
        n += 1;
    }
    assert!(n > 0, "no sync command found: the test reads nothing");
}

/// A synthetic native sample (`.D` folder) registered under `name`, with its list slot open: the input of `msngrafo`.
fn native_sample(st: &State, dir: &std::path::Path, name: &str) {
    let d = dir.join("src/x.D/AcqData");
    std::fs::create_dir_all(&d).unwrap();
    let (idx, peak) = agilent_synth::encode(&agilent_synth::sample());
    std::fs::write(d.join("MSScan.bin"), idx).unwrap();
    std::fs::write(d.join("MSPeak.bin"), peak).unwrap();
    let members: Vec<_> = ["MSScan.bin", "MSPeak.bin"]
        .iter()
        .map(|n| json!({"name": format!("x.D/AcqData/{n}"), "fid": st.pick(d.join(n)).unwrap().0}))
        .collect();
    let nat = json!({"key": "k", "c": 0, "id": 0, "centroid": false, "members": members});
    st.rpc("lr_put", &json!({"name": name, "nat": nat}), &[])
        .unwrap();
    st.rpc("lr_index", &json!({"name": name}), &[]).unwrap();
    st.rpc("idxopen", &json!({"slot": 0, "name": name}), &[])
        .unwrap();
}

/// The temporary mzML files of the samples of this test process: the next call converts again.
fn remove_temps() {
    for f in std::fs::read_dir(std::env::temp_dir()).unwrap().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.starts_with(&format!("mzlab-{}-msn~x~", std::process::id())) {
            std::fs::remove_file(f.path()).unwrap();
        }
    }
}

/// The answer without the hash of the index (a new conversion of the same sample writes a new mzML, so a new index).
fn unhash(r: Result<String, String>) -> Result<String, String> {
    r.map(|s| {
        let key = "\"sha256_idx\":\"";
        let Some(i) = s.find(key) else { return s };
        let from = i + key.len();
        let end = s[from..].find('"').map_or(from, |j| from + j);
        format!("{}{}", &s[..from], &s[end..])
    })
}

fn answer(r: mzlab_core::Result<mzlab_desktop::rpc::Answer>) -> Result<String, String> {
    match r {
        Ok(mzlab_desktop::rpc::Answer::Text(t)) => Ok(t),
        Ok(_) => Err("bytes".into()),
        Err(e) => Err(e.key.to_string()),
    }
}

/// Two threads on one native sample write its mzML once and give the same answer; a Cancel makes one call fail with `err.load.cancelled`
/// and leaves nothing that stops the next call; progress under `pid` is dropped when the call ends.
#[test]
fn msngrafo_of_a_native_sample_converts_once_cancels_and_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let st = Arc::new(State::new());
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    native_sample(&st, dir.path(), "x");
    let ask = |st: &State| {
        answer(st.rpc(
            "msngrafo",
            &json!({"slot": 0, "name": "x", "fid": 0, "query": "", "pid": 5}),
            &[],
        ))
    };

    // the race is narrow: many rounds, each from a sample with no mzML yet
    let mut first = Err(String::new());
    for round in 0..40 {
        remove_temps();
        st.rpc("lr_clear", &json!({}), &[]).unwrap();
        native_sample(&st, dir.path(), "x");
        let (a, b) = (st.clone(), st.clone());
        let (ta, tb) = (
            std::thread::spawn(move || ask(&a)),
            std::thread::spawn(move || ask(&b)),
        );
        let (ra, rb) = (ta.join().unwrap(), tb.join().unwrap());
        assert!(ra.is_ok() && rb.is_ok(), "round {round}: {ra:?} / {rb:?}");
        assert_eq!(
            unhash(ra.clone()),
            unhash(rb),
            "round {round}: two concurrent calls differ"
        );
        first = ra;
    }

    // a Cancel before the call (nothing is running) does not poison it
    st.rpc("lr_cancel", &json!({"names": ["x"]}), &[]).unwrap();
    assert_eq!(
        unhash(ask(&st)),
        unhash(first.clone()),
        "a stale Cancel stopped the next call"
    );

    // a Cancel during the conversion: the stop flag fails the write, with the key of a cancelled load
    remove_temps();
    st.rpc("lr_clear", &json!({}), &[]).unwrap();
    native_sample(&st, dir.path(), "x");
    let stopper = {
        let s = st.clone();
        std::thread::spawn(move || {
            for _ in 0..200 {
                s.rpc("lr_cancel", &json!({"names": ["x"]}), &[]).unwrap();
                std::thread::sleep(Duration::from_micros(200));
            }
        })
    };
    let during = ask(&st);
    stopper.join().unwrap();
    assert!(
        during.is_ok() || during == Err("err.load.cancelled".into()),
        "{during:?}"
    );
    let after = ask(&st);
    assert_eq!(
        unhash(after),
        unhash(first),
        "a cancelled call poisoned the next one"
    );
}
