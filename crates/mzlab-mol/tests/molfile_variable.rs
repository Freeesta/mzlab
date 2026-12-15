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
