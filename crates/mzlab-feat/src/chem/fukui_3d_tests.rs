use super::*;

/// Invented water geometry (angstrom), V2000.
fn water(extra: &str, z3: [f64; 3]) -> String {
    format!(
        "w\n  x\n\n  3  2  0  0  0  0  0  0  0  0999 V2000\n    0.0000    0.0000    0.1173 O   0  0  0  0  0  0  0  0  0  0  0  0\n    0.0000    0.7572   -0.4692 H   0  0  0  0  0  0  0  0  0  0  0  0\n    0.0000   -0.7572{:>10.4} H   0  0  0  0  0  0  0  0  0  0  0  0\n  1  2  1  0\n  1  3  1  0\n{extra}M  END\n",
        z3[2]
    )
}

#[test]
fn water_keeps_record_order_and_explicit_hydrogens() {
    let atoms = prepare(&water("", [0.0, 0.0, -0.4692])).unwrap();
    let z: Vec<u8> = atoms.iter().map(|a| a.atomic_number).collect();
    assert_eq!(z, [8, 1, 1]);
    assert_eq!(atoms.iter().map(|a| a.id).collect::<Vec<_>>(), [1, 2, 3]);
}

#[test]
fn flat_drawing_is_refused() {
    let flat = water("", [0.0, 0.0, 0.0])
        .replace("0.1173", "0.0000")
        .replace("-0.4692", " 0.0000");
    assert_eq!(prepare(&flat), Err(Error::NotThreeD));
}

#[test]
fn implicit_hydrogens_are_refused() {
    let m = "o\n  x\n\n  1  0  0  0  0  0  0  0  0  0999 V2000\n    0.0000    0.0000    0.1000 O   0  0  0  0  0  0  0  0  0  0  0  0\nM  END\n";
    assert!(matches!(
        prepare(m),
        Err(Error::ImplicitHydrogen(1)) | Err(Error::NotThreeD)
    ));
}

#[test]
fn mixture_is_refused() {
    let m = "m\n  x\n\n  2  0  0  0  0  0  0  0  0  0999 V2000\n    0.0000    0.0000    0.1000 He  0  0  0  0  0  0  0  0  0  0  0  0\n    3.0000    0.0000    0.2000 Ne  0  0  0  0  0  0  0  0  0  0  0  0\nM  END\n";
    assert_eq!(prepare(m), Err(Error::Mixture));
}

#[test]
fn stretched_bond_is_refused() {
    let m = water("", [0.0, 0.0, -0.4692]).replace("0.7572   -0.4692", "5.7572   -0.4692");
    assert_eq!(prepare(&m), Err(Error::BondLength(1)));
}

#[test]
fn charged_total_is_refused() {
    // Invented tetrahedral ammonium with explicit hydrogens.
    let m = "n\n  x\n\n  5  4  0  0  0  0  0  0  0  0999 V2000\n    0.0000    0.0000    0.0000 N   0  3  0  0  0  0  0  0  0  0  0  0\n    0.5900    0.5900    0.5900 H   0  0  0  0  0  0  0  0  0  0  0  0\n   -0.5900   -0.5900    0.5900 H   0  0  0  0  0  0  0  0  0  0  0  0\n   -0.5900    0.5900   -0.5900 H   0  0  0  0  0  0  0  0  0  0  0  0\n    0.5900   -0.5900   -0.5900 H   0  0  0  0  0  0  0  0  0  0  0  0\n  1  2  1  0\n  1  3  1  0\n  1  4  1  0\n  1  5  1  0\nM  END\n";
    assert_eq!(prepare(m), Err(Error::NotNeutralClosedShell));
}

#[test]
fn garbage_is_a_parse_error() {
    assert_eq!(prepare("not a molfile"), Err(Error::Parse));
}

#[test]
fn gate_json_gives_the_atoms_and_angstrom_of_the_shared_fixture() {
    // the fixture the app route and the molkit `.wasm` are checked against too (tests/test_molkit_wasm.py)
    let fx: serde_json::Value =
        serde_json::from_str(include_str!("../../../../tests/dati/fukui_gate.json")).unwrap();
    assert_eq!(
        gate_json(&fx["request"].to_string()).unwrap(),
        fx["gate"].as_str().unwrap()
    );
    let flat = serde_json::json!({"molfile": fx["flat_molfile"]}).to_string();
    assert_eq!(gate_json(&flat).unwrap_err().key, "error.fukui.notThreeD");
    assert_eq!(gate_json("{}").unwrap_err().key, "error.fukui.request");
}
