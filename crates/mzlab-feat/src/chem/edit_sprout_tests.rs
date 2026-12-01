//! `sprout`: the same drawing as `atom.add` plus `bond.add`, the position given or laid out, the exact inverse (`remove` of the new id), and the
//! refusals.

use crate::chem::draw::draw_json;
use mzlab_core::error::Error;
use mzlab_core::json::{self, Out, Value};

fn request(spec: &str, format: &str, edit: &str) -> String {
    let mut o = Out::default();
    o.raw("{\"spec\":")
        .str(spec)
        .raw(",\"format\":")
        .str(format);
    o.raw(",\"edit\":").str(edit).raw("}");
    o.0
}

fn molfile(spec: &str, edit: &str) -> String {
    draw_json(&request(spec, "molfile", edit)).unwrap()
}

fn scene(spec: &str, edit: &str) -> Value {
    json::parse(draw_json(&request(spec, "scene", edit)).unwrap().as_bytes()).unwrap()
}

fn xy(s: &Value) -> Vec<[f64; 2]> {
    let n = |a: &Value, k: &str| a.get(k).and_then(Value::f64).unwrap();
    s.get("atoms")
        .unwrap()
        .arr()
        .iter()
        .map(|a| [n(a, "x_a"), n(a, "y_a")])
        .collect()
}

fn failure(edit: &str) -> Error {
    draw_json(&request("CCO", "scene", edit)).expect_err("an error")
}

fn reason(e: &Error) -> &str {
    e.params
        .iter()
        .find(|p| p.0 == "reason")
        .map_or("", |p| p.1.as_str())
}

#[test]
fn a_sprout_is_an_atom_add_and_a_bond_add_in_one_operation() {
    let one = molfile(
        "CCO",
        r#"[{"op":"sprout","atom":2,"el":"N","o":2,"x":3,"y":1}]"#,
    );
    let two = molfile(
        "CCO",
        r#"[{"op":"atom.add","el":"N","x":3,"y":1},{"op":"bond.add","a":2,"b":3,"o":2}]"#,
    );
    assert_eq!(one, two);
    let a = scene(
        "CCO",
        r#"[{"op":"sprout","atom":0,"el":"F","x_a":-1.5,"y_a":0.25}]"#,
    );
    assert_eq!(xy(&a)[3], [-1.5, 0.25]);
    let bl = scene(
        "CCO",
        r#"[{"op":"sprout","atom":0,"el":"F","x":-1,"y":0.5}]"#,
    );
    assert_eq!(xy(&bl)[3], [-1.5, 0.75]);
}

#[test]
fn without_a_position_the_atom_is_laid_out_and_the_others_stay() {
    let before = xy(&scene("CCO", "[]"));
    let after = xy(&scene("CCO", r#"[{"op":"sprout","atom":1,"el":"O"}]"#));
    assert_eq!(after.len(), 4);
    assert_eq!(&after[..3], &before[..]);
    assert!(after[3].iter().all(|v| v.is_finite()));
    assert_ne!(after[3], after[1]);
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

#[test]
fn without_a_position_the_atom_goes_one_bond_length_into_the_free_direction() {
    let before = xy(&scene("CCO", "[]"));
    // from the terminal O (one neighbour): 120 degrees from that bond, 1.5 angstrom away
    let t = xy(&scene("CCO", r#"[{"op":"sprout","atom":2,"el":"C"}]"#));
    assert!((dist(t[3], before[2]) - 1.5).abs() < 1e-3);
    let (u, v) = (
        [before[1][0] - before[2][0], before[1][1] - before[2][1]],
        [t[3][0] - before[2][0], t[3][1] - before[2][1]],
    );
    let cos = (u[0] * v[0] + u[1] * v[1]) / (1.5 * 1.5);
    assert!((cos + 0.5).abs() < 1e-3, "{cos}");
    // from the middle C (two neighbours): the middle of the free angle, so it clears both
    let m = xy(&scene("CCO", r#"[{"op":"sprout","atom":1,"el":"C"}]"#));
    assert!((dist(m[3], before[1]) - 1.5).abs() < 1e-3);
    assert!(dist(m[3], before[0]) > 1.5 && dist(m[3], before[2]) > 1.5);
    // the same patch twice gives the same bytes
    assert_eq!(
        molfile("CCO", r#"[{"op":"sprout","atom":1,"el":"C"}]"#),
        molfile("CCO", r#"[{"op":"sprout","atom":1,"el":"C"}]"#)
    );
}

#[test]
fn a_second_sprout_avoids_the_first() {
    let s = xy(&scene(
        "CCO",
        r#"[{"op":"sprout","atom":1,"el":"C"},{"op":"sprout","atom":1,"el":"N"}]"#,
    ));
    assert!(dist(s[3], s[4]) > 1.0);
}

#[test]
fn remove_of_the_new_id_is_the_exact_inverse() {
    for edit in [
        r#"[{"op":"sprout","atom":1,"el":"O","x":0,"y":2}]"#,
        r#"[{"op":"sprout","atom":2,"el":"C","o":3,"x_a":4,"y_a":1}]"#,
    ] {
        let before = molfile("CCO", "[]");
        let after = molfile("CCO", edit);
        assert_ne!(before, after);
        // the molfile of the sprouted drawing is the start of the undo: the new atom is its last one (id 3)
        assert_eq!(
            molfile(&after, r#"[{"op":"remove","atoms":[3]}]"#),
            before,
            "{edit}"
        );
    }
}

#[test]
fn two_sprouts_take_the_next_free_ids() {
    let s = molfile(
        "CCO",
        r#"[{"op":"sprout","atom":0,"el":"F","x":-1,"y":0},{"op":"sprout","atom":3,"el":"Cl","x":-2,"y":0}]"#,
    );
    let t = molfile(
        "CCO",
        r#"[{"op":"atom.add","el":"F","x":-1,"y":0},{"op":"bond.add","a":0,"b":3},{"op":"atom.add","el":"Cl","x":-2,"y":0},{"op":"bond.add","a":3,"b":4}]"#,
    );
    assert_eq!(s, t);
}

#[test]
fn bad_sprouts_are_refused_with_their_reason() {
    let cases = [
        (r#"[{"op":"sprout","atom":9,"el":"O"}]"#, "unknown_atom"),
        (r#"[{"op":"sprout","atom":0}]"#, "missing_field"),
        (r#"[{"op":"sprout","el":"O"}]"#, "missing_field"),
        (r#"[{"op":"sprout","atom":0,"el":"Xx"}]"#, "bad_field"),
        (r#"[{"op":"sprout","atom":0,"el":"O","o":4}]"#, "bad_field"),
        (
            r#"[{"op":"sprout","atom":0,"el":"O","x":1}]"#,
            "missing_field",
        ),
        (
            r#"[{"op":"sprout","atom":0,"el":"O","x":1,"y":1,"x_a":1}]"#,
            "units_mixed",
        ),
        (
            r#"[{"op":"sprout","atom":0,"el":"O","chg":1}]"#,
            "unknown_field",
        ),
    ];
    for (edit, why) in cases {
        let e = failure(edit);
        assert_eq!((e.key, reason(&e)), ("err.mol.draw.edit", why), "{edit}");
    }
}
