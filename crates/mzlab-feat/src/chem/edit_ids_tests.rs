//! `ids` on `atom.set` and `bonds` on `bond.set`: a list equals the single operations one by one, refusals name the first missing target,
//! and one single operation per target is the exact inverse.

use crate::chem::draw::draw_json;
use mzlab_core::error::Error;
use mzlab_core::json::Out;

fn request(spec: &str, edit: &str) -> String {
    let mut o = Out::default();
    o.raw("{\"spec\":").str(spec).raw(",\"format\":\"molfile\"");
    o.raw(",\"edit\":").str(edit).raw("}");
    o.0
}

fn molfile(spec: &str, edit: &str) -> String {
    draw_json(&request(spec, edit)).unwrap()
}

fn failure(edit: &str) -> Error {
    draw_json(&request("CCO", edit)).expect_err("an error")
}

fn param<'a>(e: &'a Error, k: &str) -> &'a str {
    e.params
        .iter()
        .find(|p| p.0 == k)
        .map_or("", |p| p.1.as_str())
}

#[test]
fn a_list_of_atoms_equals_the_single_operations() {
    let list = molfile(
        "CCO",
        r#"[{"op":"atom.set","ids":[0,2,2],"iso":13,"label":"X"}]"#,
    );
    let singles = molfile(
        "CCO",
        r#"[{"op":"atom.set","id":0,"iso":13,"label":"X"},{"op":"atom.set","id":2,"iso":13,"label":"X"}]"#,
    );
    assert_eq!(list, singles);
    assert_ne!(list, molfile("CCO", "[]"));
}

#[test]
fn a_list_of_bonds_equals_the_single_operations() {
    let list = molfile("CCO", r#"[{"op":"bond.set","bonds":[[0,1],[2,1]],"o":2}]"#);
    let singles = molfile(
        "CCO",
        r#"[{"op":"bond.set","a":0,"b":1,"o":2},{"op":"bond.set","a":2,"b":1,"o":2}]"#,
    );
    assert_eq!(list, singles);
}

#[test]
fn one_single_operation_per_target_is_the_exact_inverse() {
    let before = molfile("CCO", "[]");
    let after = molfile(
        "CCO",
        r#"[{"op":"atom.set","ids":[0,1,2],"iso":13,"chg":0}]"#,
    );
    assert_ne!(before, after);
    let undo = r#"[{"op":"atom.set","id":0,"iso":0},{"op":"atom.set","id":1,"iso":0},{"op":"atom.set","id":2,"iso":0}]"#;
    assert_eq!(molfile(&after, undo), before);
    let bent = molfile("CCO", r#"[{"op":"bond.set","bonds":[[0,1],[1,2]],"o":2}]"#);
    assert_ne!(bent, before);
    let undo = r#"[{"op":"bond.set","a":0,"b":1,"o":1},{"op":"bond.set","a":1,"b":2,"o":1}]"#;
    assert_eq!(molfile(&bent, undo), before);
}

#[test]
fn bad_lists_are_refused_with_the_reason_of_the_single_form() {
    let cases = [
        (
            r#"[{"op":"atom.set","ids":[0,9],"iso":13}]"#,
            "unknown_atom",
            "9",
        ),
        (
            r#"[{"op":"atom.set","ids":[],"iso":13}]"#,
            "missing_field",
            "ids",
        ),
        (
            r#"[{"op":"atom.set","id":0,"ids":[0],"iso":13}]"#,
            "bad_field",
            "id and ids",
        ),
        (
            r#"[{"op":"atom.set","ids":[0]}]"#,
            "missing_field",
            "el, chg, iso, rad, h or label",
        ),
        (
            r#"[{"op":"bond.set","bonds":[[0,1],[0,2]],"o":2}]"#,
            "unknown_bond",
            "0-2",
        ),
        (
            r#"[{"op":"bond.set","bonds":[],"o":2}]"#,
            "missing_field",
            "bonds",
        ),
        (
            r#"[{"op":"bond.set","a":0,"b":1,"bonds":[[0,1]],"o":2}]"#,
            "bad_field",
            "a, b and bonds",
        ),
        (
            r#"[{"op":"bond.set","bonds":[[0]],"o":2}]"#,
            "bad_field",
            "bonds",
        ),
        (
            r#"[{"op":"bond.set","bonds":[[0,1]]}]"#,
            "missing_field",
            "o or wedge",
        ),
    ];
    for (edit, why, detail) in cases {
        let e = failure(edit);
        assert_eq!(e.key, "err.mol.draw.edit", "{edit}");
        assert_eq!(
            (param(&e, "reason"), param(&e, "detail")),
            (why, detail),
            "{edit}"
        );
    }
}

#[test]
fn a_failing_list_changes_nothing() {
    let e = failure(
        r#"[{"op":"atom.set","ids":[0,1],"iso":13},{"op":"atom.set","ids":[1,9],"iso":13}]"#,
    );
    assert_eq!(param(&e, "index"), "1");
}
