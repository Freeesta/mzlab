//! `api/spectrum` on cells whose summed intensity is zero or negative (zero-padded or baseline-subtracted scans), in the app and in the `.wasm`: both
//! engines give the same bytes, and each cell keeps a real m/z (the plain mean of the m/z of the cell), never 0 or about 1e27.
use super::{compare, from_wasm, run_wasm, Got};
use mzlab_desktop::State;
use serde_json::{json, Value};

const ZERO: &str = "zero.mzML";

/// Three centroid MS1 scans at RT 0.1, 0.2 and 0.3: (200, 10) (300, M) (400, 30) with M = 0, M = -5, and two points of one cell adding up to 0.
fn zero_mzml() -> Vec<u8> {
    use mzlab_core::mzml::Spectrum;
    use mzlab_core::mzmlwrite::{Header, MzmlWriter};
    let h = Header {
        run: "zero".into(),
        sources: vec![ZERO.into()],
        software: ("mzLab".into(), "0".into()),
        ..Default::default()
    };
    let mut w = MzmlWriter::new(Vec::new(), &h).unwrap();
    w.open_spectra(3).unwrap();
    let scans: [(Vec<f64>, Vec<f32>); 3] = [
        (vec![200.0, 300.0, 400.0], vec![10.0, 0.0, 30.0]),
        (vec![200.0, 300.0, 400.0], vec![10.0, -5.0, 30.0]),
        (
            vec![200.0, 300.0, 300.02, 400.0],
            vec![10.0, 4.0, -4.0, 30.0],
        ),
    ];
    for (t, (mz, intensity)) in scans.into_iter().enumerate() {
        let s = Spectrum {
            index: t,
            id: format!("scan={}", t + 1),
            level: 1,
            rt: 0.1 * (t + 1) as f64,
            polarity: 1,
            mz,
            intensity,
            ..Default::default()
        };
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

#[test]
fn a_cell_without_positive_intensity_gives_the_same_mz_in_the_app_and_in_the_wasm() {
    let Ok(pkg) = std::env::var("MZLAB_WASM_PKG") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(ZERO);
    std::fs::write(&file, zero_mzml()).unwrap();
    let st = State::new();
    st.set_data_folder(dir.path().join("app"));
    st.set_index_folder(dir.path().join("idx")).unwrap();
    let (fid, _) = st.pick(file.clone()).unwrap();
    st.rpc("lr_put", &json!({"name": ZERO, "fid": fid}), &[])
        .unwrap();
    st.rpc("lr_index", &json!({"name": ZERO}), &[]).unwrap();
    let route = |q: &str| json!({"op": "route", "slot": 0, "path": "/api/spectrum", "query": q});
    // one scan each (the cell at 0, at -5 and at 0 from two points), and the window of all three
    let plan = vec![
        json!({"op": "idxopen", "slot": 0, "name": ZERO}),
        route("?k=0&level=1&rt0=0.09&rt1=0.11"),
        route("?k=0&level=1&rt0=0.19&rt1=0.21"),
        route("?k=0&level=1&rt0=0.29&rt1=0.31"),
        route("?k=0&level=1&rt0=0&rt1=1"),
    ];
    let idx = dir.path().join("idx").join(format!("{ZERO}.mzidx"));
    let wasm = run_wasm(&pkg, dir.path(), &idx, &file, &plan);
    compare(&st, fid, &plan, &wasm, &[1, 2, 3, 4]);
    for (k, w) in wasm.iter().enumerate().skip(1) {
        let Got::Text(t) = from_wasm(w) else {
            panic!("step {k}: not a text")
        };
        let j: Value = serde_json::from_str(&t).unwrap();
        for m in j["mz"].as_array().unwrap() {
            let m = m.as_f64().unwrap();
            assert!(
                (200.0..=400.0).contains(&m),
                "step {k}: m/z {m} outside the scans in {t}"
            );
        }
        assert_eq!(j["mz"].as_array().unwrap().len(), 3, "step {k}: {t}");
    }
}
