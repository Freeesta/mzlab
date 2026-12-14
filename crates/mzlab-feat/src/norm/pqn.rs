//! Probabilistic quotient normalisation (Dieterle 2006) of the areas of a table: each file is first scaled to the same total area, then divided by
//! the median of its quotients against a reference profile, the median per row over the QC files (all files that decide when there is no QC file).
//! The factor of a file is the one number `view` multiplies its cells by, like the other methods.

use super::{decides, mean, measured, median};
use crate::aligned::Aligned;
use crate::samples::Sample;

/// The files that make the reference profile: the QC files that decide and have a total, else every file that decides and has one.
fn reference_files(samples: &[Sample], scale: &[f64]) -> Vec<usize> {
    let ok = |k: usize| decides(&samples[k]) && scale[k].is_finite() && scale[k] > 0.0;
    let qc: Vec<usize> = (0..samples.len())
        .filter(|&k| ok(k) && samples[k].kind == "qc")
        .collect();
    if qc.is_empty() {
        (0..samples.len()).filter(|&k| ok(k)).collect()
    } else {
        qc
    }
}

/// One factor per file (NaN for a file with no cell that counts, or none that a reference row shares). `totals` is the total area of every file
/// (NaN for none), as the `sum` method reads it.
pub(super) fn factors(t: &Aligned, samples: &[Sample], totals: &[f64]) -> Vec<f64> {
    let target = mean(
        &(0..t.n_files)
            .filter(|&k| decides(&samples[k]) && totals[k].is_finite())
            .map(|k| totals[k])
            .collect::<Vec<_>>(),
    );
    let scale: Vec<f64> = totals
        .iter()
        .map(|&s| {
            if s.is_finite() && s > 0.0 {
                target / s
            } else {
                f64::NAN
            }
        })
        .collect();
    let refs = reference_files(samples, &scale);
    let reference: Vec<f64> = (0..t.len())
        .map(|r| {
            median(
                refs.iter()
                    .filter_map(|&k| measured(t, r, k).map(|a| a * scale[k]))
                    .collect(),
            )
        })
        .collect();
    (0..t.n_files)
        .map(|k| {
            if !scale[k].is_finite() {
                return f64::NAN;
            }
            let q: Vec<f64> = (0..t.len())
                .filter(|&r| reference[r].is_finite() && reference[r] > 0.0)
                .filter_map(|r| measured(t, r, k).map(|a| a * scale[k] / reference[r]))
                .collect();
            let d = median(q);
            if d.is_finite() && d > 0.0 {
                scale[k] / d
            } else {
                f64::NAN
            }
        })
        .collect()
}
