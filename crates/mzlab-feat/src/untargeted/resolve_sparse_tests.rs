//! The span path of the resolver against the dense one on random sparse traces, and a count of the values it sorts (work, not seconds).

use super::*;
use std::cell::Cell;

thread_local! {
    /// Values `quantile_padded` has sorted on this thread.
    pub(super) static SORTED: Cell<usize> = const { Cell::new(0) };
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

/// A run of `n` scans with a few bursts of signal (ties, negatives and -0.0 in the mix when `odd`).
fn trace(r: &mut Lcg, n: usize, odd: bool) -> (Chrom, usize, usize) {
    let mut y = vec![0.0; n];
    let (lo, len) = (r.next() as usize % n, 1 + r.next() as usize % 60);
    let hi = (lo + len).min(n - 1);
    for v in &mut y[lo..=hi] {
        *v = match r.next() % 6 {
            0 => 0.0,
            1 if odd => -((r.next() % 5) as f64),
            2 if odd => -0.0,
            3 => 4e4, // ties
            _ => (r.next() % 400_000) as f64,
        };
    }
    let mz = y
        .iter()
        .map(|&v| if v != 0.0 { 250.5 } else { 0.0 })
        .collect();
    (Chrom { mz, y }, lo, hi)
}

#[test]
fn padded_quantile_matches_the_dense_one() {
    let mut r = Lcg(7);
    for round in 0..400 {
        let n = 1 + r.next() as usize % 300;
        let (c, lo, hi) = trace(&mut r, n, round % 2 == 1);
        let q = [0.0, 0.25, 0.5, 0.85, 1.0, 1.7][round % 6];
        let dense = quantile(&c.y, q);
        let sparse = quantile_padded(&c.y[lo..=hi], n - (hi - lo + 1), q);
        assert_eq!(dense.to_bits(), sparse.to_bits(), "round {round}");
    }
    assert_eq!(quantile_padded(&[], 0, 0.5), 0.0);
    assert_eq!(quantile_padded(&[], 5, 0.85), quantile(&[0.0; 5], 0.85));
    assert_eq!(
        quantile_padded(&[0.0, -0.0], 0, 0.3).to_bits(),
        quantile(&[0.0, -0.0], 0.3).to_bits()
    );
}

#[test]
fn span_resolver_matches_the_dense_one() {
    let mut r = Lcg(11);
    let mut found = 0;
    for round in 0..600 {
        let n = 8 + r.next() as usize % 400;
        let (c, lo, hi) = trace(&mut r, n, false);
        let rt: Vec<f64> = (0..n).map(|i| 0.2 + i as f64 * 0.01).collect();
        let mut p = MinParams {
            min_abs_height: 1e4,
            search_rt: 0.03,
            min_points: 3,
            ..MinParams::default()
        };
        p.adjust_edges = round % 2 == 0;
        p.chrom_threshold = [0.0, 0.5, 0.85][round % 3];
        let dense = resolve_on(&c, &c.y, &rt, &p);
        found += dense.len();
        assert_eq!(
            dense,
            resolve_span(&c, &c.y, &rt, &p, lo, hi),
            "round {round}"
        );
    }
    assert!(found > 50, "the cases must hold peaks ({found})");
}

#[test]
fn only_the_span_is_sorted() {
    let n = 100_000;
    let mut y = vec![0.0; n];
    for (k, v) in y[70_000..70_040].iter_mut().enumerate() {
        *v = 1e5 * (1.0 - (k as f64 - 20.0).abs() / 21.0); // a triangle: apex well over its edges
    }
    let mz = y
        .iter()
        .map(|&v| if v > 0.0 { 300.0 } else { 0.0 })
        .collect();
    let c = Chrom { mz, y };
    let rt: Vec<f64> = (0..n).map(|i| i as f64 * 0.01).collect();
    SORTED.with(|s| s.set(0));
    let f = resolve_span(&c, &c.y, &rt, &MinParams::default(), 70_000, 70_039);
    assert_eq!(f.len(), 1);
    // span + 3 scans of padding on each side, never the run
    assert_eq!(SORTED.with(Cell::get), 40 + 6);
}
