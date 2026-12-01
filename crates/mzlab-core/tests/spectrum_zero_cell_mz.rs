//! A cell of `/api/spectrum` whose summed intensity is zero or negative keeps a real m/z (the plain mean of the m/z of the cell): it was
//! `smy / sy.max(1e-12)`, m/z 0 for an intensity of 0 and about 1e27 for a negative one. Cells with a positive sum keep the weighted m/z.
//! The scans are written by the test (synthetic data only).

use mzlab_core::idxread::Index;
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::routes::{Query, Routes};
use mzlab_core::upload::prepare;

/// The scans of `zero_cell_mzml`: the middle point has intensity 0, then -5, then two points in one cell that add up to 0.
const SCANS: [&[(f64, f32)]; 3] = [
    &[(200.0, 10.0), (300.0, 0.0), (400.0, 30.0)],
    &[(200.0, 10.0), (300.0, -5.0), (400.0, 30.0)],
    &[(200.0, 10.0), (300.0, 4.0), (300.02, -4.0), (400.0, 30.0)],
];

/// Three centroid MS1 scans, one per entry of `SCANS`, at RT 0.1, 0.2 and 0.3.
pub fn zero_cell_mzml() -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "zero".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(SCANS.len()).unwrap();
    for (i, pts) in SCANS.iter().enumerate() {
        let s = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 0.1 * (i + 1) as f64,
            polarity: 1,
            mz: pts.iter().map(|p| p.0).collect(),
            intensity: pts.iter().map(|p| p.1).collect(),
            ..Default::default()
        };
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

fn routes() -> Routes<Vec<u8>> {
    let mzml = zero_cell_mzml();
    let size = mzml.len() as u64;
    let mut src = mzml.clone();
    let p = prepare(&mut src, size, "zero.mzML").unwrap();
    let (idx, _) = build_mzml_to_vec(&p.table, &mzml, 64 << 20).unwrap();
    let len = idx.len() as u64;
    Routes::new(Index::open(idx, len).unwrap())
}

fn points(r: &mut Routes<Vec<u8>>, q: &str) -> Vec<(f64, f64)> {
    let text = r
        .handle("/api/spectrum", &Query::parse(q))
        .unwrap()
        .unwrap();
    let j: serde_json::Value = serde_json::from_str(&text).unwrap();
    let col = |k: &str| {
        j[k].as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect::<Vec<_>>()
    };
    col("mz").into_iter().zip(col("y")).collect()
}

#[test]
fn a_cell_without_positive_intensity_keeps_its_mz() {
    let mut r = routes();
    for (scan, want) in [(0.1, 0.0), (0.2, -5.0), (0.3, 0.0)] {
        let q = format!("k=0&level=1&rt0={}&rt1={}", scan - 0.01, scan + 0.01);
        let p = points(&mut r, &q);
        assert_eq!(p.len(), 3, "{q}: {p:?}");
        assert_eq!(p[0], (200.0, 10.0), "{q}");
        assert_eq!(p[2], (400.0, 30.0), "{q}");
        assert!(
            (p[1].0 - 300.0).abs() < 0.05,
            "{q}: m/z {} of the cell",
            p[1].0
        );
        assert_eq!(p[1].1, want, "{q}");
    }
}

#[test]
fn a_window_over_all_the_scans_has_no_mz_outside_the_range() {
    let mut r = routes();
    for p in points(&mut r, "k=0&level=1&rt0=0&rt1=1") {
        assert!(
            (200.0..=400.0).contains(&p.0),
            "m/z {} outside the scans",
            p.0
        );
    }
    // the summed spectrum of the same window
    for p in points(&mut r, "k=0&level=1&rt0=0&rt1=1&mode=sum") {
        assert!(
            (200.0..=400.0).contains(&p.0),
            "m/z {} outside the scans (sum)",
            p.0
        );
    }
}
