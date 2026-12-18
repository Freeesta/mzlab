use super::super::fukui_3d::{prepare, Error};

/// V2000 record from invented coordinates: (element, charge code, x, y, z) and 1-based bonds (a, b, order).
fn molfile(atoms: &[(&str, u8, f64, f64, f64)], bonds: &[(usize, usize, u8)]) -> String {
    let mut s = format!(
        "t\n  x\n\n{:>3}{:>3}  0  0  0  0  0  0  0  0999 V2000\n",
        atoms.len(),
        bonds.len()
    );
    for (el, chg, x, y, z) in atoms {
        s += &format!(
            "{x:>10.4}{y:>10.4}{z:>10.4} {el:<3} 0{chg:>3}  0  0  0  0  0  0  0  0  0  0\n"
        );
    }
    for (a, b, o) in bonds {
        s += &format!("{a:>3}{b:>3}{o:>3}  0\n");
    }
    s + "M  END\n"
}

/// 1,2-dichloroethene; `twist` puts the second chlorine out of the plane.
fn dichloroethene(twist: bool) -> String {
    let far = if twist {
        (1.4, 0.0, 1.2)
    } else {
        (1.4, -1.2, 0.001)
    };
    let h2 = if twist {
        (1.2, 0.0, -0.9)
    } else {
        (1.2, 0.9, 0.0)
    };
    molfile(
        &[
            ("C", 0, -0.67, 0.0, 0.0),
            ("C", 0, 0.67, 0.0, 0.0),
            ("Cl", 0, -1.4, 1.2, 0.0),
            ("H", 0, -1.2, -0.9, 0.0),
            ("Cl", 0, far.0, far.1, far.2),
            ("H", 0, h2.0, h2.1, h2.2),
        ],
        &[(1, 2, 2), (1, 3, 1), (1, 4, 1), (2, 5, 1), (2, 6, 1)],
    )
}

/// Bromochlorofluoromethane; `flat` puts F, Cl and Br in one plane with the carbon.
fn chfclbr(flat: bool) -> String {
    let (f, cl, br) = if flat {
        ((-0.9, -0.5, 0.0), (0.9, -0.5, 0.0), (0.0, 1.0, 0.0))
    } else {
        (
            (-0.63, -0.63, 0.63),
            (-0.63, 0.63, -0.63),
            (0.63, -0.63, -0.63),
        )
    };
    molfile(
        &[
            ("C", 0, 0.0, 0.0, 0.0),
            ("F", 0, f.0, f.1, f.2),
            ("Cl", 0, cl.0, cl.1, cl.2),
            ("Br", 0, br.0, br.1, br.2),
            ("H", 0, 0.63, 0.63, if flat { 0.05 } else { 0.63 }),
        ],
        &[(1, 2, 1), (1, 3, 1), (1, 4, 1), (1, 5, 1)],
    )
}

#[test]
fn nitro_group_with_paired_charges_is_accepted() {
    let m = molfile(
        &[
            ("C", 0, 0.0, 0.0, 0.0),
            ("N", 3, 1.5, 0.0, 0.0),
            ("O", 5, 2.1, 1.05, 0.1),
            ("O", 0, 2.1, -1.05, 0.05),
            ("H", 0, -0.4, 1.0, 0.1),
            ("H", 0, -0.4, -0.5, 0.9),
            ("H", 0, -0.4, -0.5, -0.9),
        ],
        &[
            (1, 2, 1),
            (2, 3, 1),
            (2, 4, 2),
            (1, 5, 1),
            (1, 6, 1),
            (1, 7, 1),
        ],
    );
    assert_eq!(prepare(&m).unwrap().len(), 7);
}

#[test]
fn too_many_hydrogens_on_a_neutral_atom_are_refused() {
    // Four hydrogens on an uncharged nitrogen: an ammonium written without its charge.
    let m = molfile(
        &[
            ("N", 0, 0.0, 0.0, 0.0),
            ("H", 0, 0.59, 0.59, 0.59),
            ("H", 0, -0.59, -0.59, 0.59),
            ("H", 0, -0.59, 0.59, -0.59),
            ("H", 0, 0.59, -0.59, -0.59),
        ],
        &[(1, 2, 1), (1, 3, 1), (1, 4, 1), (1, 5, 1)],
    );
    assert_eq!(prepare(&m), Err(Error::Protonation(1)));
}

#[test]
fn zwitterion_with_separated_charges_is_refused() {
    let m = molfile(
        &[
            ("N", 3, 0.0, 0.0, 0.0),
            ("C", 0, 1.5, 0.0, 0.0),
            ("O", 5, 2.2, 1.1, 0.1),
            ("H", 0, -0.4, 0.9, 0.3),
            ("H", 0, -0.4, -0.5, 0.8),
            ("H", 0, -0.4, -0.5, -0.8),
            ("H", 0, 1.9, -0.9, 0.4),
            ("H", 0, 1.9, -0.3, -0.9),
        ],
        &[
            (1, 2, 1),
            (2, 3, 1),
            (1, 4, 1),
            (1, 5, 1),
            (1, 6, 1),
            (2, 7, 1),
            (2, 8, 1),
        ],
    );
    assert_eq!(prepare(&m), Err(Error::Protonation(1)));
}

#[test]
fn metal_is_unsupported_chemistry() {
    let m = molfile(&[("Fe", 0, 0.0, 0.0, 0.1)], &[]);
    assert_eq!(prepare(&m), Err(Error::UnsupportedElement(1)));
}

#[test]
fn flat_stereo_centre_is_refused_and_a_tetrahedral_one_accepted() {
    assert_eq!(prepare(&chfclbr(true)), Err(Error::StereoAmbiguous(1)));
    assert_eq!(prepare(&chfclbr(false)).unwrap().len(), 5);
}

#[test]
fn twisted_double_bond_is_refused_and_a_planar_one_accepted() {
    assert_eq!(
        prepare(&dichloroethene(true)),
        Err(Error::StereoAmbiguous(1))
    );
    assert_eq!(prepare(&dichloroethene(false)).unwrap().len(), 6);
}

#[test]
fn several_sdf_records_are_refused() {
    let one = chfclbr(false);
    assert_eq!(
        prepare(&format!("{one}$$$$\n{one}$$$$\n")),
        Err(Error::SeveralRecords)
    );
}
