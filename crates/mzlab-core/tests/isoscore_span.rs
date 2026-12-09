//! The theoretical pattern spans the whole isotope envelope: a Br6 formula runs to M+12 and an organotin formula keeps 120Sn as its base
//! peak (`isoscore::pattern_span`); CHNO formulas keep the old M+6.5 cut. Invented formulas; the same checks run on the Python reference.

use mzlab_core::isoscore::{fine_pattern, merge_res, pattern_span};

fn counts(f: &[(&str, i64)]) -> Vec<(String, i64)> {
    f.iter().map(|(e, k)| (e.to_string(), *k)).collect()
}

#[test]
fn a_br6_pattern_runs_to_m_plus_12() {
    let f = counts(&[("C", 12), ("H", 4), ("Br", 6), ("O", 1)]);
    let p = merge_res(fine_pattern(&f, 1, 0.001).unwrap(), 70_000.0);
    let at = |d: f64| {
        p.iter()
            .find(|q| (q.mz - p[0].mz - d).abs() < 0.01)
            .map(|q| q.rel)
    };
    assert!((at(5.994).unwrap() - 100.0).abs() < 1e-9); // the base peak is 79Br3 81Br3
    for (d, lo, hi) in [(7.992, 72.0, 75.0), (9.990, 28.0, 30.0), (11.988, 4.5, 5.2)] {
        let r = at(d).unwrap_or(0.0);
        assert!(r > lo && r < hi, "M+{d}: {r}");
    }
}

#[test]
fn an_organotin_keeps_120sn_as_base_peak() {
    let f = counts(&[("C", 12), ("H", 27), ("Sn", 1)]);
    let p = merge_res(fine_pattern(&f, 1, 0.001).unwrap(), 70_000.0);
    let top = p
        .iter()
        .fold(&p[0], |a, b| if b.rel > a.rel { b } else { a });
    assert!(
        (top.mz - p[0].mz - 7.998).abs() < 0.01,
        "base peak at M+{}",
        top.mz - p[0].mz
    );
    assert!(p
        .iter()
        .any(|q| (q.mz - p[0].mz - 11.999).abs() < 0.01 && q.rel > 10.0)); // 124Sn
}

#[test]
fn chno_keeps_the_old_span() {
    assert_eq!(
        pattern_span(&counts(&[("C", 30), ("H", 50), ("N", 4), ("O", 8)])),
        6.5
    );
    assert!(
        (pattern_span(&counts(&[("C", 6), ("Cl", 2), ("S", 1)])) - 6.5 - 3.0 * 1.997).abs() < 0.01
    );
}
