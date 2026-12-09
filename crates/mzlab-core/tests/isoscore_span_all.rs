//! An invented organotin has its 120Sn peak as the base peak of the pattern (Sn is in the full isotope table, feature `isotopi-tutti`).

use mzlab_core::isoscore::fine_pattern;

#[test]
fn an_organotin_has_120sn_as_base_peak() {
    let f: Vec<(String, i64)> = [("C", 12), ("H", 27), ("Sn", 1)]
        .iter()
        .map(|(e, k)| (e.to_string(), *k))
        .collect();
    let p = fine_pattern(&f, 1, 0.001).unwrap();
    let base = p.iter().max_by(|a, b| a.rel.total_cmp(&b.rel)).unwrap();
    let off = base.mz - p[0].mz;
    assert!((7.5..9.5).contains(&off), "base peak at M+{off}");
}
