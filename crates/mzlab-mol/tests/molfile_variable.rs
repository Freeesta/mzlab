//! V3000 variable attachment points (`ENDPTS ... ATTACH=ANY`): read into the `variable` layer, written back, kept through renumbering.

use mzlab_mol::Mol;

/// Toluene-like ring (6 carbons) with a methyl on a star atom that may sit on ring atoms 1, 3 or 5.
const FILE: &str = "
  test

  0  0  0     0  0            999 V3000
M  V30 BEGIN CTAB
M  V30 COUNTS 8 7 0 0 0
M  V30 BEGIN ATOM
M  V30 1 C 0 1 0 0
M  V30 2 C 0.9 0.5 0 0
M  V30 3 C 0.9 -0.5 0 0
M  V30 4 C 0 -1 0 0
M  V30 5 C -0.9 -0.5 0 0
M  V30 6 C -0.9 0.5 0 0
M  V30 7 C 3 0 0 0
M  V30 8 * 1.4 0 0 0
M  V30 END ATOM
M  V30 BEGIN BOND
M  V30 1 1 1 2
M  V30 2 2 2 3
M  V30 3 1 3 4
M  V30 4 2 4 5
M  V30 5 1 5 6
M  V30 6 2 6 1
M  V30 7 1 8 7 ENDPTS=(3 1 3 5) ATTACH=ANY
M  V30 END BOND
M  V30 END CTAB
M  END
";

#[test]
fn reads_the_open_attachment() {
    let m = Mol::from_molfile(FILE).unwrap();
    assert_eq!(m.atoms.len(), 7, "the star is not an atom");
    assert_eq!(m.variable.len(), 1);
    assert_eq!(
        (m.variable[0].sub, m.variable[0].ends.clone()),
        (6, vec![0, 2, 4])
    );
    assert!(
        m.bonds.iter().any(|b| (b.a, b.b) == (0, 6)),
        "real bond to the first end"
    );
    m.validate().unwrap();
}

#[test]
fn round_trips_through_the_writer() {
    let m = Mol::from_molfile(FILE).unwrap();
    let text = m.to_molfile("t");
    assert!(text.contains("ENDPTS=(3 1 3 5) ATTACH=ANY"), "{text}");
    assert!(text.contains("COUNTS 8 7"), "{text}");
    let back = Mol::from_molfile(&text).unwrap();
    assert_eq!(back.variable, m.variable);
    assert_eq!(back.to_molfile("t"), text);
}

#[test]
fn survives_renumbering() {
    let m = Mol::from_molfile(FILE).unwrap();
    let r = m.renumbered(&[6, 5, 4, 3, 2, 1, 0]).unwrap();
    assert_eq!(r.variable[0].sub, 0);
    assert_eq!(r.variable[0].ends, vec![6, 4, 2]);
    r.validate().unwrap();
}

#[test]
fn refuses_damaged_attachments() {
    for bad in [
        FILE.replace("(3 1 3 5)", "(2 1 3 5)"),
        FILE.replace("ATTACH=ANY", "ATTACH=ALL"),
        FILE.replace("(3 1 3 5)", "(3 1 3 99)"),
        FILE.replace("(3 1 3 5)", "(1 1)"),
    ] {
        assert!(Mol::from_molfile(&bad).is_err(), "{bad}");
    }
}

#[test]
fn refuses_a_star_without_an_attachment_bond() {
    let text = FILE
        .replace("COUNTS 8 7", "COUNTS 8 6")
        .replace("M  V30 7 1 8 7 ENDPTS=(3 1 3 5) ATTACH=ANY\n", "");
    assert!(Mol::from_molfile(&text).is_err());
}

#[test]
fn two_attachments_keep_their_star_order_on_a_second_write() {
    // the first attachment starts at ring atom 5, the second at ring atom 1: the sorted bonds come in the other order
    let two = FILE
        .replace("COUNTS 8 7", "COUNTS 10 8")
        .replace("ENDPTS=(3 1 3 5)", "ENDPTS=(3 5 1 3)")
        .replace(
            "M  V30 8 * 1.4 0 0 0\n",
            "M  V30 8 * 1.4 0 0 0\nM  V30 9 O 3 3 0 0\nM  V30 10 * 2 2 0 0\n",
        )
        .replace(
            "M  V30 END BOND",
            "M  V30 8 1 10 9 ENDPTS=(2 1 4) ATTACH=ANY\nM  V30 END BOND",
        );
    let m = Mol::from_molfile(&two).unwrap();
    assert_eq!(m.variable.len(), 2);
    let first = m.to_molfile("t");
    let again = Mol::from_molfile(&first).unwrap();
    assert_eq!(again.to_molfile("t"), first);
}

#[test]
fn refuses_a_duplicate_attachment() {
    let mut m = Mol::from_molfile(FILE).unwrap();
    let dup = m.variable[0].clone();
    m.variable.push(dup);
    assert!(m.validate().is_err(), "the same bond twice");
}

#[test]
fn a_stereo_centre_keeps_its_mark_when_one_of_its_bonds_is_variable() {
    const CHIRAL: &str = "
  t

  4  3  0  0  0  0  0  0  0  0999 V2000
    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    1.0000    0.0000    0.0000 F   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000    1.0000    0.0000 Cl  0  0  0  0  0  0  0  0  0  0  0  0
   -1.0000   -0.5000    0.0000 Br  0  0  0  0  0  0  0  0  0  0  0  0
  1  2  1  1
  1  3  1  0
  1  4  1  0
M  END
";
    let mut m = Mol::from_molfile(CHIRAL).unwrap();
    assert_eq!(m.stereo.len(), 1);
    m.variable.push(mzlab_mol::Variable {
        sub: 1,
        ends: vec![0, 2],
    });
    // the F-C bond is now an attachment bond: the mark moves to another bond of the centre
    let back = Mol::from_molfile(&m.to_molfile("t")).unwrap();
    assert_eq!(back.stereo.len(), 1, "{}", m.to_molfile("t"));
    assert_eq!(back.stereo[0], m.stereo[0]);
}
