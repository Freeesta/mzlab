//! Tests of the InChI reader: golden SMILES of well-known small molecules written as InChI, the charge and mobile-hydrogen cases, and
//! the texts that are refused.

use super::from_inchi;

fn smiles(t: &str) -> String {
    let d = from_inchi(t).unwrap_or_else(|e| panic!("{t}: {}", e.key));
    d.choices
        .iter()
        .find(|n| n.key == "inchi_smiles")
        .unwrap()
        .value
        .clone()
}

#[test]
fn small_molecules_come_back_with_their_bond_orders() {
    let g = [
        ("InChI=1S/C2H6O/c1-2-3/h3H,2H2,1H3", "[CH3][CH2][OH]"),
        (
            "InChI=1S/C6H6/c1-2-4-6-5-3-1/h1-6H",
            "[CH]1=[CH][CH]=[CH][CH]=[CH]1",
        ),
        ("InChI=1S/C2H3N/c1-2-3/h1H3", "[CH3][C]#[N]"),
        (
            "InChI=1S/C2H4O2/c1-2(3)4/h1H3,(H,3,4)",
            "[CH3][C]([OH])=[O]",
        ),
        (
            "InChI=1S/C8H10N4O2/c1-10-4-9-6-5(10)7(13)12(3)8(14)11(6)2/h4H,1-3H3",
            "[CH3][N]1[CH]=[N][C]2=[C]1[C]([N]([CH3])[C]([N]2[CH3])=[O])=[O]",
        ),
        (
            "InChI=1S/C3H9NO/c1-4(2,3)5/h1-3H3",
            "[CH3][N]([CH3])([CH3])=[O]",
        ),
    ];
    for (t, want) in g {
        assert_eq!(smiles(t), want, "{t}");
    }
}

#[test]
fn charge_comes_from_p_and_q_and_is_logged() {
    assert_eq!(
        smiles("InChI=1S/C2H4O2/c1-2(3)4/h1H3,(H,3,4)/p-1"),
        "[CH3][C]([O-])=[O]"
    );
    assert_eq!(smiles("InChI=1S/H3N/h1H3/p+1"), "[NH4+]");
    assert_eq!(smiles("InChI=1S/ClH/h1H/p-1"), "[Cl-]");
    let d = from_inchi("InChI=1S/ClH/h1H/p-1").unwrap();
    assert!(d
        .choices
        .iter()
        .any(|n| n.key == "inchi_charge" && n.value.starts_with("net charge -1")));
}

#[test]
fn layers_that_are_not_read_are_reported_not_hidden() {
    let d = from_inchi("InChI=1S/C2H6O/c1-2-3/h3H,2H2,1H3/b/t/s").unwrap();
    let w = d
        .warnings
        .iter()
        .find(|n| n.key == "inchi_layers_not_read")
        .unwrap();
    assert_eq!(w.value, "/b /t /s");
}

#[test]
fn a_text_that_cannot_be_read_is_refused_with_a_reason() {
    for t in [
        "InChI=1/C2H6O/c1-2-3/h3H,2H2,1H3",  // not a standard InChI
        "InChI=1S/C2H6O/c1-2-9/h3H,2H2,1H3", // an atom beyond the formula
        "InChI=1S/C2H6O/c1-2-3/h3H,2H3,1H3", // hydrogens that do not add up
        "InChI=1S/2CH4/h2*1H4",              // a multiplier
        "InChI=1S/C2H6O/c1-2(3/h3H,2H2,1H3", // a branch that never closes
        "InChI=1S/H2/h1H",                   // no heavy atom
        "InChI=1S/C2H8/c1-2/h1-2H4",         // valence 5 on carbon
    ] {
        let e = from_inchi(t)
            .err()
            .unwrap_or_else(|| panic!("{t} was read"));
        assert_eq!(e.key, "err.mol.draw.inchi", "{t}");
    }
}
