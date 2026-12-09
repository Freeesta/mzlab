//! Tests of `legacy::dig`.

use super::*;

/// A table without TP view: the parent is the row at its m/z, not row 0 (the default `parent_row` of an empty `tp/2` block).
#[test]
fn parent_row_without_tp_view() {
    let p = super::super::series::parent(r#"{"name": "p", "neutral": "C21H32N2O2"}"#).unwrap();
    let t = Aligned {
        n_files: 2,
        mz: vec![200.1, p.mz + 0.0003, p.mz - 0.0002],
        rt: vec![2.62, 1.0, 4.0],
        area: vec![9e9, 9e9, 3e8, 2e8, 1e5, 1e5],
        ..Aligned::default()
    };
    assert!(t.tp.is_empty() && t.tp.parent_row == 0);
    assert_eq!(parent_row(&t, &p, &[]), Some(1));
}

/// The RT given by the user picks the row nearest to it; with no RT the files at time 0 decide, not the largest area of the whole series.
#[test]
fn parent_row_by_rt_and_by_t0() {
    let mk = |rt: &str| {
        super::super::series::parent(&format!(r#"{{"neutral": "C10H18O5"{rt}}}"#)).unwrap()
    };
    let p = mk("");
    let t = Aligned {
        n_files: 2,
        mz: vec![p.mz, p.mz],
        rt: vec![13.38, 16.53],
        area: vec![8e6, 1e6, 1e6, 9e6],
        ..Aligned::default()
    };
    let f = |t: f64| FileIn {
        name: String::new(),
        label: String::new(),
        kind: "hr".into(),
        time: Some(t),
        t,
        cond: String::new(),
        replicate: None,
        order: 0,
    };
    let files = [f(0.0), f(30.0)];
    assert_eq!(parent_row(&t, &p, &files), Some(0), "the t0 decides");
    assert_eq!(parent_row(&t, &p, &[]), Some(1), "no t0: the whole series");
    assert_eq!(parent_row(&t, &mk(r#", "rt": 16.5"#), &files), Some(1));
}

/// The adduct of the parent sets its ion formula and m/z; the default is [M+H]+ and an unknown one is refused.
#[test]
fn parent_adducts() {
    let par = |a: &str| {
        super::super::series::parent(&format!(r#"{{"neutral": "C10H18O5", "adduct": "{a}"}}"#))
    };
    let h = par("[M+H]+").unwrap();
    assert_eq!(h.ion_formula(), "C10H19O5");
    let na = par("[M+Na]+").unwrap();
    assert_eq!(na.ion_formula(), "C10H18NaO5");
    assert!((na.mz - h.mz - 21.98194).abs() < 1e-4, "{} {}", na.mz, h.mz);
    assert_eq!(par("[M+NH4]+").unwrap().ion_formula(), "C10H22NO5");
    assert_eq!(par("[M-H]-").unwrap().ion_formula(), "C10H17O5");
    assert_eq!(par("[M+HCOO]-").unwrap().ion_formula(), "C11H19O7");
    assert!(par("[M+Xx]+").is_err());
    let d = super::super::series::parent(r#"{"neutral": "C10H18O5"}"#).unwrap();
    assert_eq!((d.adduct.as_str(), d.mz), ("[M+H]+", h.mz));
}

/// The rows that the TP view marks as in-source fragments are the ones left out of the candidates, in order of m/z.
#[test]
fn isf_rows_are_the_marked_ones() {
    use crate::tp::{TpBlock, ST_TP};
    let t = Aligned {
        n_files: 1,
        mz: vec![257.102, 200.0, 113.06],
        rt: vec![13.4, 5.0, 13.3],
        tp: TpBlock {
            status: vec![ST_ISF, ST_TP, ST_ISF],
            ..TpBlock::default()
        },
        ..Aligned::default()
    };
    assert_eq!(isf_rows(&t), vec![2, 0]);
    assert!(isf_rows(&Aligned {
        n_files: 1,
        mz: vec![1.0],
        ..Aligned::default()
    })
    .is_empty());
}

/// A change that gains some elements and loses others names both: `+O-H2` is not a loss of H2O, `+H-Cl` is not a gain of HCl.
#[test]
fn delta_names_mixed_changes() {
    let d = |f: &str, p: &str| delta(&parse_formula(f).unwrap(), &parse_formula(p).unwrap());
    assert_eq!(d("C10H18O6", "C10H18O5"), "+O");
    assert_eq!(d("C10H16O5", "C10H18O5"), "-H2");
    assert_eq!(d("C10H16O6", "C10H18O5"), "+O-H2");
    assert_eq!(d("C6H6N2O", "C6H5ClN2O"), "+H-Cl");
    assert_eq!(d("C9H9NO", "C10H12N2O"), "-CH3N");
}
