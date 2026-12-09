//! The isotope score with the fine structure resolved: each theoretical peak takes the closest observed peak of its window, so an observed
//! spectrum equal to the theory scores near 1 even when 15N sits a few mDa below 13C (invented formula and intensities).

use mzlab_core::isoscore::{fine_pattern, isotope_score, merge_res, IsoOpts};

fn counts(f: &[(&str, i64)]) -> Vec<(String, i64)> {
    f.iter().map(|(e, k)| (e.to_string(), *k)).collect()
}

#[test]
fn an_exact_resolved_pattern_scores_near_one() {
    let f = counts(&[("C", 25), ("H", 37), ("N", 4), ("O", 4)]);
    let o = IsoOpts {
        r200: 240_000.0,
        sigma_ppm: 5.0,
        sigma_int: 0.1,
        min_rel: 0.1,
        noise_rel: 0.1,
        norm: "max",
    };
    // the theory itself (as the score builds it) as the observed spectrum: 15N (M+0.9970) and 13C (M+1.0034) are both there, 6.3 mDa apart
    let obs: Vec<(f64, f64)> = merge_res(fine_pattern(&f, 1, 0.001).unwrap(), o.r200)
        .iter()
        .filter(|p| p.rel >= o.min_rel)
        .map(|p| (p.mz, p.rel))
        .collect();
    assert!(obs.len() >= 3);
    let s = isotope_score(&f, 1, &obs, &o).unwrap();
    assert!(s.score > 0.95, "score {}", s.score);
    // every matched peak is the one at its own mass
    for p in &s.peaks {
        if let Some(m) = p.obs_mz {
            assert!((m - p.mz).abs() < 1e-6, "{} took {}", p.mz, m);
        }
    }
}
