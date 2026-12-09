//! The theoretical pattern of a polyhalogenated formula is whole (Br6 reaches M+12). Invented formulas.

use mzlab_core::isoscore::{fine_pattern, span_of};

fn counts(f: &[(&str, i64)]) -> Vec<(String, i64)> {
    f.iter().map(|(e, k)| (e.to_string(), *k)).collect()
}

#[test]
fn a_br6_pattern_reaches_m_plus_12() {
    let f = counts(&[("C", 6), ("Br", 6)]);
    assert_eq!(span_of(&f), 18.0);
    let p = fine_pattern(&f, 1, 0.001).unwrap();
    let top = p.last().unwrap().mz - p[0].mz;
    assert!(top >= 12.0, "last peak at M+{top}");
    assert!(
        p.iter()
            .any(|q| ((q.mz - p[0].mz) - 12.0).abs() < 0.1 && q.rel > 1.0),
        "no peak at M+12"
    );
}

#[test]
fn a_formula_without_cl_br_s_keeps_the_old_cut() {
    let f = counts(&[("C", 25), ("H", 37), ("N", 4), ("O", 4)]);
    assert_eq!(span_of(&f), 6.0);
    let p = fine_pattern(&f, 1, 0.001).unwrap();
    assert!(p.last().unwrap().mz - p[0].mz <= 6.5);
}
