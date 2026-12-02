//! A long file operation does not hold the engine mutex: while `lr_valida` validates a large synthetic mzML, `lr_stat` of another call answers at once.
//! A source test keeps `data_list`, `save_copy` and `conv_save` off the main thread (no sync `#[tauri::command]` reaches them).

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
