//! Basic score behaviour (identical, disjoint, empty, tolerance, hand-computed entropy, modified cosine at both shifts).
//! These cases used to run against the removed JavaScript scorer; the expected values are unchanged.
use mzlab_lib::scores::{modified_cosine, pair_scores, Spec};

fn spec(mz: &[f64], it: &[f64], prec: f64) -> Spec {
    Spec {
        mz: mz.to_vec(),
        it: it.to_vec(),
        prec,
    }
}

#[test]
fn identical_spectra_score_one() {
    let s = spec(
        &[100.0, 150.0, 200.0, 250.0],
        &[1000.0, 500.0, 250.0, 100.0],
        0.0,
    );
    let r = pair_scores(&s, &s, 0.01);
    assert!((r.cosine - 1.0).abs() < 1e-9 && (r.entropy - 1.0).abs() < 1e-9 && r.shared == 4);
}

#[test]
fn spectra_without_common_peaks_score_zero() {
    let a = spec(&[100.0, 150.0, 200.0], &[10.0, 5.0, 2.0], 0.0);
    let b = spec(&[101.0, 151.5, 300.0], &[10.0, 5.0, 2.0], 0.0);
    let r = pair_scores(&a, &b, 0.01);
    assert!(r.cosine == 0.0 && r.entropy.abs() < 1e-9 && r.shared == 0);
}

#[test]
fn a_spectrum_without_intensity_scores_zero() {
    let full = spec(&[100.0, 150.0, 200.0], &[10.0, 50.0, 100.0], 0.0);
    for empty in [spec(&[], &[], 0.0), spec(&[120.0, 180.0], &[0.0, 0.0], 0.0)] {
        for (a, b) in [(&full, &empty), (&empty, &full), (&empty, &empty)] {
            let r = pair_scores(a, b, 0.01);
            assert!(r.entropy == 0.0 && r.cosine == 0.0, "{r:?}");
        }
    }
}

#[test]
fn tolerance_decides_the_pairs_and_partial_overlap_is_between() {
    let a = spec(&[100.0, 150.0, 200.0], &[10.0, 8.0, 6.0], 0.0);
    let b = spec(&[100.004, 150.5, 200.008], &[10.0, 8.0, 6.0], 0.0);
    let (tight, loose) = (pair_scores(&a, &b, 0.01), pair_scores(&a, &b, 1.0));
    assert!(tight.shared == 2 && loose.shared == 3);
    assert!(0.0 < tight.cosine && tight.cosine < loose.cosine && loose.cosine <= 1.0);
    assert!(0.0 < tight.entropy && tight.entropy < 1.0);
}

#[test]
fn entropy_matches_a_hand_computation_for_two_peaks() {
    // A = two equal peaks (S = ln 2 < 3: weight 0.25 + 0.25 S), B = one peak (S = 0, p = 1).
    let r = pair_scores(
        &spec(&[100.0, 200.0], &[1.0, 1.0], 0.0),
        &spec(&[100.0], &[1.0], 0.0),
        0.01,
    );
    let w = 0.25 + 0.25 * 2f64.ln();
    let t = 2.0 * 0.5f64.powf(w);
    let pa = [0.5f64.powf(w) / t, 0.5f64.powf(w) / t];
    let m = [(pa[0] + 1.0) / 2.0, pa[1] / 2.0];
    let h = |p: &[f64]| {
        -p.iter()
            .filter(|v| **v > 0.0)
            .map(|v| v * v.ln())
            .sum::<f64>()
    };
    let expected = 1.0 - (2.0 * h(&m) - h(&pa)) / 4f64.ln();
    assert!(
        (r.entropy - expected).abs() < 1e-9,
        "{} vs {expected}",
        r.entropy
    );
}

#[test]
fn modified_cosine_matches_at_shift_zero_and_at_the_precursor_difference() {
    let lib = spec(
        &[60.5, 100.1, 150.2, 200.3, 250.4],
        &[100.0, 400.0, 900.0, 300.0, 200.0],
        300.1,
    );
    let q = spec(
        &[60.5, 100.1, 166.2, 216.3, 266.4],
        &[100.0, 400.0, 900.0, 300.0, 200.0],
        316.1,
    );
    let r = modified_cosine(&q, &lib, 0.01);
    let plain = pair_scores(&q, &lib, 0.01);
    assert!(r.matched == 5 && r.shifted == 3 && r.cosine > 0.99 && plain.cosine < 0.5);
    assert!((r.delta - 16.0).abs() < 1e-6);
}
