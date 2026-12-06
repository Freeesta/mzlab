//! The picture of a `feature-decisions/1`: the atoms of `interp/1` are those of the drawing, the change in orange, a loss in grey, the whole parent bare.

use super::*;

const DOC: &str = r#"{"schema":"feature-decisions/1","id":7,"level":"3a","note":"MS3 pending","structure":{"smiles":"Oc1ccccc1Cl","drawing":{"mode":"structure","atoms":[2],"lost":[7,2],"label":"+O","uncertainty":"none"}}}"#;

#[test]
fn the_atoms_of_interp_are_the_atoms_of_the_drawing() {
    for s in [
        "Oc1ccccc1Cl",
        "CC(=O)Nc1ccc(O)cc1",
        "OC(=O)c1ccccc1[N+](=O)[O-]",
    ] {
        let a = crate::chem::graph::Mol::parse(s).unwrap();
        let b = mzlab_mol::Mol::from_smiles(s).unwrap();
        let ea: Vec<&str> = a.atoms.iter().map(|x| x.el.as_str()).collect();
        let eb: Vec<&str> = b.atoms.iter().map(|x| x.el.as_str()).collect();
        assert_eq!(ea, eb, "{s}");
    }
}

#[test]
fn the_change_is_orange_a_loss_grey_and_defaults_are_written() {
    let d = drawn(DOC).unwrap();
    let v = mzlab_core::json::parse(d.as_bytes()).unwrap();
    assert_eq!(v.get("by").and_then(Value::str), Some("user"));
    let s = v.get("structure").unwrap();
    assert_eq!(s.get("by").and_then(Value::str), Some("structure.render"));
    let svg = s.get("svg").and_then(Value::str).unwrap();
    assert!(svg.starts_with("<svg ") && svg.contains("#f9c98f") && svg.contains("#cccccc"));
    // drawn again from the SMILES: the same bytes, whatever svg came in
    assert_eq!(drawn(&d).unwrap(), d);
    assert_eq!(
        request(s),
        r#"{"spec":"Oc1ccccc1Cl","format":"svg","cip":"off","highlight":[{"atoms":[2],"color":"orange"},{"atoms":[7],"color":"gray"}]}"#
    );
    // a bracket around the whole parent marks nothing
    let whole = DOC
        .replace(r#""mode":"structure""#, r#""mode":"bracket""#)
        .replace(r#""lost":[7,2]"#, r#""lost":[]"#);
    let w = mzlab_core::json::parse(drawn(&whole).unwrap().as_bytes()).unwrap();
    assert!(request(w.get("structure").unwrap()).ends_with(r#""highlight":[]}"#));
}

#[test]
fn empty_is_empty_and_a_bad_structure_is_the_card_error() {
    assert_eq!(drawn("").unwrap(), "");
    assert_eq!(drawn("  \n").unwrap(), "");
    let e = drawn(&DOC.replace("Oc1ccccc1Cl", "C1CC(")).unwrap_err();
    assert_eq!(
        (e.key, e.params[0].1.as_str()),
        ("err.card.decisions", "structure")
    );
    let e = drawn(&DOC.replace("[2]", "[40]")).unwrap_err();
    assert_eq!(e.key, "err.card.decisions");
}
