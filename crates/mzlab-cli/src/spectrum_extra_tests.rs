//! `spectrum get --scan` carries the extra per-peak arrays of the scan (charge, signal-to-noise) as `evidence.extra_arrays`, and nothing for a scan without.

use mzlab_core::json::parse;
use mzlab_core::mzml::{Extra, Spectrum};
use mzlab_core::mzmlwrite::{Header, MzmlWriter, SpectrumExtra};

use crate::extract::tests::{dir, run};

#[test]
fn the_extra_arrays_of_a_scan_are_in_its_evidence() {
    let d = dir("spec_extra");
    let mut w = MzmlWriter::new(Vec::new(), &Header::default()).unwrap();
    w.open_spectra(2).unwrap();
    for k in 0..2 {
        let s = Spectrum {
            index: k,
            id: format!("scan={}", k + 1),
            level: 1,
            rt: k as f64,
            polarity: 1,
            mz: vec![100.0, 200.0, 300.0],
            intensity: vec![10.0, 20.0, 30.0],
            ..Default::default()
        };
        let arrays = if k == 0 {
            vec![Extra {
                index: 0,
                cv: "MS:1000516".into(),
                name: "charge array".into(),
                values: vec![1.0, 2.0, 3.0],
            }]
        } else {
            vec![]
        };
        w.spectrum_with(
            &s,
            &SpectrumExtra {
                arrays,
                ..Default::default()
            },
        )
        .unwrap();
    }
    w.close_spectra().unwrap();
    let f = d.join("e.mzML");
    std::fs::write(&f, w.finish().unwrap()).unwrap();
    let f = f.to_string_lossy().into_owned();
    let get = |no: &str| {
        let o = run(&["spectrum", "get", &f, "--scan", no]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        String::from_utf8(o.stdout).unwrap()
    };
    let with = get("1");
    let v = parse(with.trim().as_bytes()).unwrap();
    let e = v.get("evidence").unwrap().get("extra_arrays").unwrap();
    assert!(
        with.contains("\"extra_arrays\":[{\"cv\":\"MS:1000516\",\"name\":\"charge array\",\"values\":[1,2,3]}]"),
        "{with} {e:?}"
    );
    assert!(!get("2").contains("extra_arrays"));
    let _ = std::fs::remove_dir_all(d);
}
