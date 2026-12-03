//! Unit tests of `pfas`: formulas read by symbol, mass defect per carbon, fragments and losses with their ppm error.

use super::*;

#[test]
fn formulas_are_read_by_symbol() {
    assert_eq!(
        (
            atoms("C8F15O2", "C"),
            atoms("C8F15O2", "F"),
            atoms("F3Cl2", "C")
        ),
        (8, 15, 0)
    );
    assert_eq!(atoms("CF3", "C"), 1);
    let r = vec![
        ("C24HN2O4S".to_string(), -0.1),
        ("C8F15O2".to_string(), 0.3),
        ("C10HF8N2O7".to_string(), -0.6),
    ];
    assert_eq!(pick_formula(&r, 3), Some(("C8F15O2".to_string(), 0.3, 2)));
    assert_eq!(pick_formula(&r[..1], 3), None);
}

#[test]
fn mass_defect_per_carbon() {
    let (mc, d, md) = mdc(412.9664, 8).unwrap();
    assert!(
        (mc - 51.6208).abs() < 1e-3 && (d - md / 8.0).abs() < 1e-12 && (md + 0.0336).abs() < 1e-6
    );
    assert!(mdc(412.9664, 0).is_none());
}

fn anion(n: u32) -> f64 {
    f64::from(n) * 12.0 + f64::from(2 * n + 1) * 18.99840316273 + ELECTRON
}

#[test]
fn fragments_and_losses_are_counted_with_their_error() {
    let mz = [anion(1), anion(2), anion(3), anion(4), 368.97657, 250.1234];
    let y = [30.0, 40.0, 100.0, 60.0, 80.0, 90.0];
    let ev = search(&mz, &y, 412.9664, -1, 5.0, 1.0);
    let ids: Vec<&str> = ev.frags.iter().map(|h| h.id).collect();
    assert_eq!(ids, ["CF3", "C2F5", "C3F7", "C4F9"]);
    assert_eq!(ev.losses.iter().map(|h| h.id).collect::<Vec<_>>(), ["CO2"]);
    assert!(ev.frags.iter().all(|h| h.ppm.abs() < 1e-3) && ev.losses[0].ppm.abs() < 2.0);
    assert_eq!((ev.cf2, ev.n()), (3, 6));
    // an unrelated spectrum has no evidence, and the polarity counts
    let other = search(
        &[101.0233, 155.5, 210.7, 288.1],
        &[100.0, 40.0, 30.0, 20.0],
        412.9664,
        -1,
        5.0,
        1.0,
    );
    assert_eq!(other.n(), 0);
    assert!(search(&mz, &y, 412.9664, 1, 5.0, 1.0).frags.is_empty());
    // a peak under min_rel is not searched
    assert!(search(
        &mz,
        &[0.5, 0.5, 0.5, 0.5, 100.0, 90.0],
        412.9664,
        -1,
        5.0,
        1.0
    )
    .frags
    .is_empty());
}
