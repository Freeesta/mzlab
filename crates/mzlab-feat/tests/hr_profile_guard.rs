//! A high-resolution profile file is centroided before detection (`centroid` auto of `features.detect`, HRMS audit B2): the ppm channels are narrower
//! than a profile peak, so detecting the raw points cuts one ion into several rows. Synthetic data only: three ions, 40 ppm FWHM, 2 mDa sampling,
//! the measure of the queue row. A centroid file of the same ions is left as it is (same rows, same recipe text).

use mzlab_core::idxread::{Index, ReadAt};
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::upload::prepare;
use mzlab_feat::lrscreen::{adjusted, centroid_wanted, Switch};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::series::analyse_file;

const IONS: [(f64, f64); 3] = [(200.1012, 4.0e6), (350.2034, 3.0e6), (480.3056, 2.0e6)];

/// 60 MS1 scans of an Orbitrap-like file: each ion elutes as a Gaussian in RT; `profile` writes every ion as a 40 ppm FWHM peak on a 2 mDa grid.
fn index(profile: bool) -> Vec<u8> {
    index_with(profile, 40)
}

/// `index` with `background` weak ions per scan (0: only the three ions, too few isolated peaks for the centroider to measure a width).
fn index_with(profile: bool, background: usize) -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "hrp".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(60).unwrap();
    for i in 0..60 {
        let rt = 0.02 * i as f64;
        let level = (-((rt - 0.6) * (rt - 0.6)) / (2.0 * 0.08 * 0.08)).exp();
        let (mut mz, mut y) = (Vec::new(), Vec::new());
        // 40 weak background ions per scan at fixed invented masses, as every real profile scan has: they give the centroider its width
        let noise = (0..background).map(|k| {
            (
                120.0 + 17.3 * k as f64 + 0.0137 * k as f64,
                3.0e4 * (1.0 + 0.3 * ((k * 7 + i) % 5) as f64),
            )
        });
        let mut all: Vec<(f64, f64)> = IONS
            .iter()
            .map(|&(m, a)| (m, a * level))
            .chain(noise)
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (m, h) in all {
            if profile {
                let s = m * 40e-6 / 2.3548;
                let lo = ((m - 3.0 * s) / 0.002).floor() as i64;
                let hi = ((m + 3.0 * s) / 0.002).ceil() as i64;
                for k in lo..=hi {
                    let x = k as f64 * 0.002;
                    mz.push(x);
                    y.push((h * (-((x - m) * (x - m)) / (2.0 * s * s)).exp()) as f32);
                }
            } else {
                mz.push(m);
                y.push(h as f32);
            }
        }
        w.spectrum(&Spectrum {
            index: i,
            id: format!("controllerType=0 controllerNumber=1 scan={}", i + 1),
            level: 1,
            rt,
            polarity: 1,
            profile,
            filter: format!(
                "FTMS + {} ESI Full ms [100.0000-900.0000]",
                if profile { "p" } else { "c" }
            ),
            precursor: None,
            mz,
            intensity: y,
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    let mzml = w.finish().unwrap();
    let mut src = mzml.clone();
    let p = prepare(&mut src, mzml.len() as u64, "hrp.mzML").unwrap();
    build_mzml_to_vec(&p.table, &mzml, 64 << 20).unwrap().0
}

fn open(b: Vec<u8>) -> Index<Box<dyn ReadAt>> {
    let n = b.len() as u64;
    Index::open(Box::new(b) as Box<dyn ReadAt>, n).unwrap()
}

/// The rows of the file under the recipe of `features` with the switch `centroid`, and that recipe.
fn rows(profile: bool, centroid: Switch) -> (Vec<f64>, Recipe) {
    rows_of(index(profile), centroid)
}

fn rows_of(b: Vec<u8>, centroid: Switch) -> (Vec<f64>, Recipe) {
    let mut ix = open(b);
    assert!(ix.hr1(), "the synthetic file must read as high resolution");
    let mut r = Recipe::for_index(&mut ix).unwrap();
    assert!(!r.is_lr());
    r.screen.centroid = centroid;
    let r = adjusted(&mut ix, r).unwrap();
    let f = analyse_file(&mut ix, &r).unwrap();
    (f.mz.clone(), r)
}

fn per_ion(mz: &[f64]) -> Vec<usize> {
    IONS.iter()
        .map(|(m, _)| mz.iter().filter(|x| ((*x - m) / m).abs() < 60e-6).count())
        .collect()
}

#[test]
fn a_high_resolution_profile_file_is_centroided_and_gives_one_row_per_ion() {
    let (mz, r) = rows(true, Switch::Auto);
    assert!(r.screen.centroided);
    assert_eq!(per_ion(&mz), vec![1, 1, 1], "{mz:?}");
    assert_eq!(mz.len(), 3, "{mz:?}");
    for (m, _) in IONS {
        let best = mz
            .iter()
            .map(|x| ((x - m) / m * 1e6).abs())
            .fold(f64::MAX, f64::min);
        assert!(best < 2.0, "{m}: {best} ppm");
    }
}

#[test]
fn with_centroid_off_the_profile_points_are_detected_and_one_ion_splits() {
    // the defect the guard removes: the same file detected on its raw points gives several rows for an ion
    let (mz, r) = rows(true, Switch::Off);
    assert!(!r.screen.centroided);
    assert!(per_ion(&mz).iter().any(|&n| n > 1), "{mz:?}");
}

#[test]
fn a_high_resolution_centroid_file_is_left_as_it_is() {
    let mut ix = open(index(false));
    let r = Recipe::for_index(&mut ix).unwrap();
    assert!(!centroid_wanted(&mut ix, &r));
    let (auto, ra) = rows(false, Switch::Auto);
    let (off, ro) = rows(false, Switch::Off);
    assert_eq!(auto, off);
    assert!(!ra.screen.centroided && !ro.screen.centroided);
    assert_eq!(per_ion(&auto), vec![1, 1, 1]);
}

#[test]
fn a_width_that_cannot_be_measured_falls_back_to_a_high_resolution_one() {
    // without background ions the centroider finds too few isolated peaks: the unit-resolution 0.7 Da would melt the file into one centroid per Da
    let mut ix = open(index_with(true, 0));
    let c = mzlab_core::centroids::centroid_index(&mut ix, Default::default())
        .unwrap()
        .unwrap();
    assert_eq!(c.estimate.peaks, 0);
    assert_eq!(c.estimate.params.w, mzlab_core::centroids::HR_FALLBACK_FWHM);
    let (mz, _) = rows_of(index_with(true, 0), Switch::Auto);
    assert_eq!(per_ion(&mz), vec![1, 1, 1], "{mz:?}");
}
