//! Analytical checks for the manually selected noise region. The residual
//! standard deviation is measured after removing linear drift, with divisor n - 1.

use mzlab_core::peakq_lr::{lr_edges_detail, noise_sd, LrParams, NoiseMode};

const T: [f64; 7] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];

#[test]
fn a_repeated_decimal_is_exactly_quiet() {
    for v in [0.1, -0.1, 0.0, 1.0, f64::MAX] {
        assert_eq!(noise_sd(&T, &[v; 7], 0.0, 6.0), Some(0.0));
    }
    assert_eq!(noise_sd(&T, &[0.1; 7], 0.0, 3.0), None);
}

#[test]
fn drift_is_removed_on_irregular_times_in_either_direction() {
    let t = [0.0, 1.0, 3.0, 5.0, 6.0];
    let drift = [10.0, 12.0, 16.0, 20.0, 22.0];
    // Residuals [1, -1, 0, -1, 1] are orthogonal to both time and a constant.
    let noisy = [11.0, 11.0, 16.0, 19.0, 23.0];
    for (a, b) in [(0.0, 6.0), (6.0, 0.0)] {
        assert_eq!(noise_sd(&t, &drift, a, b), Some(0.0));
        assert_eq!(noise_sd(&t, &noisy, a, b), Some(1.0));
    }
}

#[test]
fn tiny_nonconstant_noise_survives() {
    let y = [1e-60, -1e-60, 0.0, -1e-60, 1e-60];
    let sd = noise_sd(&T[..5], &y, 0.0, 4.0).unwrap();
    assert!((sd / 1e-60 - 1.0).abs() < 1e-14);
}

#[test]
fn a_non_finite_region_cannot_define_noise() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut y = [1.0; 7];
        y[2] = bad;
        assert_eq!(noise_sd(&T, &y, 0.0, 6.0), None);
        let mut t = T;
        t[2] = bad;
        assert_eq!(noise_sd(&t, &[1.0; 7], 0.0, 6.0), None);
        assert_eq!(noise_sd(&T, &[1.0; 7], bad, 6.0), None);
        assert_eq!(noise_sd(&T, &[1.0; 7], 0.0, bad), None);
    }
}

#[test]
fn intensities_outside_the_zone_do_not_change_noise() {
    let y = [f64::NAN, 1.0, -1.0, 0.0, -1.0, 1.0, f64::INFINITY];
    assert_eq!(noise_sd(&T, &y, 1.0, 5.0), Some(1.0));
}

#[test]
fn a_non_finite_residual_is_unavailable() {
    let y = [0.0, f64::MAX, 0.0, -f64::MAX, 0.0, 0.0, 0.0];
    assert_eq!(noise_sd(&T, &y, 0.0, 6.0), None);
}

#[test]
fn the_detector_falls_back_to_residual_noise_for_a_flat_reference() {
    let t: Vec<f64> = (0..=120).map(|i| f64::from(i) / 16.0).collect();
    let mut y: Vec<f64> = t
        .iter()
        .map(|x| 0.1 + (100.0 - 200.0 * (x - 4.0).abs()).max(0.0))
        .collect();
    let detect =
        |y: &[f64], p: LrParams| lr_edges_detail(&t, y, 4.0, 0.0, false, &p).unwrap().noise;
    let manual = LrParams {
        noise: NoiseMode::Manual,
        nr0: 0.0,
        nr1: t[6],
        ..Default::default()
    };
    let residual = detect(&y, LrParams::default());
    assert!(residual > 0.0);
    assert_eq!(detect(&y, manual), residual);
    // A non-flat reference still supplies the detector's own noise estimate.
    y[3] += 1.0;
    let sd = noise_sd(&t, &y, manual.nr0, manual.nr1).unwrap();
    assert!(sd > 0.0);
    assert_eq!(detect(&y, manual), sd);
}
