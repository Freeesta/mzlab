//! `mzlab-cli spectrum get --scan N --json` on a scan with a point of intensity 0 and one of intensity -5 (zero-padded and baseline-subtracted data):
//! the point keeps its m/z (it was m/z 0 and about 1e27), its intensity is the one in the file, and the other points are unchanged. Synthetic data only.

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use std::process::Command;

/// Two centroid MS1 scans (1 and 2): (200, 10) (300, `middle`) (400, 30), with `middle` = 0 in the first and -5 in the second.
fn mzml() -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "zero".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(2).unwrap();
    for (i, middle) in [0.0f32, -5.0].into_iter().enumerate() {
        let s = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 0.1 * (i + 1) as f64,
            polarity: 1,
            mz: vec![200.0, 300.0, 400.0],
            intensity: vec![10.0, middle, 30.0],
            ..Default::default()
        };
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

#[test]
fn a_point_with_no_positive_intensity_keeps_its_mz() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("zero.mzML");
    std::fs::write(&file, mzml()).unwrap();
    for (scan, middle) in [(1, 0.0), (2, -5.0)] {
        let o = Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
            .args([
                "spectrum",
                "get",
                file.to_str().unwrap(),
                "--scan",
                &scan.to_string(),
                "--json",
                "--cache",
            ])
            .arg(d.path().join("cache"))
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        let j: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        let got: Vec<Vec<f64>> = serde_json::from_value(j["points"].clone()).unwrap();
        assert_eq!(
            got,
            vec![vec![200.0, 10.0], vec![300.0, middle], vec![400.0, 30.0]],
            "scan {scan}"
        );
    }
}
