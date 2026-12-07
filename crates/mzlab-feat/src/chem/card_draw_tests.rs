//! The picture of a `feature-decisions/1`: the atoms of `interp/1` are those of the drawing, the change in orange, a loss in grey, the whole parent bare;
//! the accepted structure drawn bare with its formula and mass, kept when its SMILES cannot be read.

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

#[test]
fn the_accepted_structure_is_drawn_with_its_formula_and_never_blocks() {
    let acc = r#","accepted":{"smiles":"Oc1ccccc1","name":"phenol","from":"assistant"}}"#;
    let with = format!("{}{acc}", &DOC[..DOC.len() - 1]);
    let d = drawn(&with).unwrap();
    // the rest of the document keeps its bytes: the accepted structure is only added at the end
    let plain = drawn(DOC).unwrap();
    assert!(!plain.contains("accepted") && d.starts_with(&plain[..plain.len() - 1]));
    let v = mzlab_core::json::parse(d.as_bytes()).unwrap();
    let a = v.get("accepted").unwrap();
    let t = |k| a.get(k).and_then(Value::str);
    assert_eq!(
        (t("by"), t("from"), t("formula")),
        (Some("user"), Some("assistant"), Some("C6H6O"))
    );
    assert_eq!(a.get("mono_mass").and_then(Value::f64), Some(94.041865));
    // drawn bare: no highlight colour
    let svg = t("svg").unwrap();
    assert!(svg.starts_with("<svg ") && !svg.contains("#f9c98f") && !svg.contains("#cccccc"));
    assert_eq!(v.get("level").and_then(Value::str), Some("3a"));
    assert_eq!(drawn(&d).unwrap(), d);
    // a SMILES that cannot be read stays with the key of the refusal: the card is written all the same
    let bad = drawn(&with.replace("Oc1ccccc1\",\"name", "C1CC(\",\"name")).unwrap();
    let b = mzlab_core::json::parse(bad.as_bytes()).unwrap();
    let a = b.get("accepted").unwrap();
    assert_eq!(a.get("smiles").and_then(Value::str), Some("C1CC("));
    assert!(a.get("svg").unwrap().is_null() && a.get("formula").unwrap().is_null());
    assert!(a
        .get("error")
        .and_then(Value::str)
        .is_some_and(|k| k.starts_with("err.")));
    assert_eq!(drawn(&bad).unwrap(), bad);
    // no SMILES at all is not an accepted structure
    let e = drawn(&with.replace("Oc1ccccc1\",\"name", " \",\"name")).unwrap_err();
    assert_eq!(
        (e.key, e.params[0].1.as_str()),
        ("err.card.decisions", "accepted.smiles")
    );
}
