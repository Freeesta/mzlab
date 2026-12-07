//! `peak1d::peaks`: a candidate that fails the gates (too few points, S/N too low) removes only its own extent from the search, so the real peaks
//! of a trace with a spike are still found and the skipped candidate is counted.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use mzlab_core::peak1d::{peaks, peaks_counted, SnrBasis};

/// A 0..8 min trace at 0.02 min: peaks of 2e4 at 2.0 min and 1e4 at 4.0 min (sigma 0.06 min), a flat 100 counts baseline with a small ripple, and
/// one-point spikes of `(time, height)` added on top.
fn trace(spikes: &[(f64, f64)]) -> (Vec<f64>, Vec<f64>) {
    let t: Vec<f64> = (0..401).map(|i| f64::from(i) * 0.02).collect();
    let y = t
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let g = |c: f64, h: f64| h * (-((x - c) / 0.06).powi(2) / 2.0).exp();
            let spike: f64 = spikes
                .iter()
                .filter(|(s, _)| (s - x).abs() < 0.01)
                .map(|(_, h)| h)
                .sum();
            100.0 + 5.0 * ((i as f64) * 1.7).sin() + g(2.0, 2e4) + g(4.0, 1e4) + spike
        })
        .collect();
    (t, y)
}

fn assert_both(found: &[mzlab_core::peak1d::Found], what: &str) {
    assert_eq!(found.len(), 2, "{what}: {found:?}");
    assert!((found[0].apex_rt - 2.0).abs() < 0.03, "{what}: {found:?}");
    assert!((found[1].apex_rt - 4.0).abs() < 0.03, "{what}: {found:?}");
    assert!(found[0].height > found[1].height, "{what}");
}

#[test]
fn a_spike_above_the_peaks_does_not_hide_them() {
    for smooth in [3, 1] {
        for spike in [3e4, 1e5] {
            let (t, y) = trace(&[(5.0, spike)]);
            let f = peaks(&t, &y, smooth, 5, 3.0, 5);
            assert_both(&f, &format!("smooth {smooth}, spike {spike}"));
        }
    }
}

#[test]
fn the_skipped_spike_is_counted() {
    let (t, y) = trace(&[(5.0, 3e4)]);
    let (f, skipped) = peaks_counted(&t, &y, 3, 5, 3.0, 5, SnrBasis::Raw);
    assert_both(&f, "counted");
    assert_eq!(skipped, 1);
    let (t, y) = trace(&[]);
    assert_eq!(peaks_counted(&t, &y, 3, 5, 3.0, 5, SnrBasis::Raw).1, 0);
}

#[test]
fn max_still_caps_the_output_highest_first() {
    let (t, y) = trace(&[(5.0, 1e5)]);
    let f = peaks(&t, &y, 3, 5, 3.0, 1);
    assert_eq!(f.len(), 1);
    assert!((f[0].apex_rt - 2.0).abs() < 0.03);
}

#[test]
fn a_trace_of_only_spikes_ends_with_no_peak() {
    let t: Vec<f64> = (0..200).map(|i| f64::from(i) * 0.02).collect();
    let y: Vec<f64> = (0..200)
        .map(|i| if i % 40 == 3 { 5e3 } else { 100.0 })
        .collect();
    for smooth in [3, 1] {
        let (f, skipped) = peaks_counted(&t, &y, smooth, 5, 3.0, 5, SnrBasis::Raw);
        assert!(f.is_empty(), "{f:?}");
        assert!(skipped > 0);
    }
}

#[test]
fn a_long_noise_trace_ends_in_time_with_no_peak() {
    let n = 7200;
    let t: Vec<f64> = (0..n).map(|i| f64::from(i) / 120.0).collect();
    let mut s = 12345u64;
    let y: Vec<f64> = (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            100.0 + ((s >> 33) as f64 / f64::from(1u32 << 31) - 0.5) * 10.0
        })
        .collect();
    let started = std::time::Instant::now();
    let (f, _) = peaks_counted(&t, &y, 3, 5, 3.0, 5, SnrBasis::Raw);
    assert!(f.is_empty(), "{f:?}");
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    eprintln!("noise trace: {:?}", started.elapsed());
}

/// A run that starts on the falling flank of a peak: the flank is never a peak, wherever the run starts. With a start of 0.02 min the span
/// asked as centre and tolerance lost its first point to rounding, and the flank came out as a peak at 0.07 min.
#[test]
fn a_flank_at_the_start_of_the_run_is_not_a_peak() {
    for start in [0.0, 0.02, 0.07, 0.13] {
        let t: Vec<f64> = (0..60).map(|i| start + f64::from(i) * 0.05).collect();
        let y: Vec<f64> = t
            .iter()
            .map(|x| {
                1000.0 * (-(x - start).powi(2) / 0.05).exp()
                    + 500.0 * (-(x - 2.0 - start).powi(2) / 0.01).exp()
                    + 5.0
                    + (x * 977.0).sin()
            })
            .collect();
        let found = peaks(&t, &y, 3, 3, 3.0, 5);
        assert_eq!(found.len(), 1, "start {start}: {found:?}");
        assert!(
            (found[0].apex_rt - 2.0 - start).abs() < 0.03,
            "start {start}: {found:?}"
        );
    }
}
