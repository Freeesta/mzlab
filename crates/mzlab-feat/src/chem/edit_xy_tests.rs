//! `atoms.xy`: positions set in bond lengths (`xy`) or angstrom (`xy_a`) and rounded, the refusals, and apply-then-undo returning the identical document.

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

fn scene(spec: &str, edit: &str) -> Value {
    json::parse(draw_json(&request(spec, "scene", edit)).unwrap().as_bytes()).unwrap()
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

/// The scene positions `[x_a, y_a]` of every atom.
fn xy(s: &Value) -> Vec<[f64; 2]> {
    let n = |a: &Value, k: &str| a.get(k).and_then(Value::f64).unwrap();
    s.get("atoms")
        .unwrap()
        .arr()
        .iter()
        .map(|a| [n(a, "x_a"), n(a, "y_a")])
        .collect()
}

/// The inverse: the same operation with the positions the scene showed before.
fn inverse(before: &[[f64; 2]], atoms: &[usize]) -> String {
    let ids: Vec<String> = atoms.iter().map(usize::to_string).collect();
    let pts: Vec<String> = atoms
        .iter()
        .map(|&i| format!("[{},{}]", before[i][0], before[i][1]))
        .collect();
    format!(
        "[{{\"op\":\"atoms.xy\",\"atoms\":[{}],\"xy_a\":[{}]}}]",
        ids.join(","),
        pts.join(",")
    )
}

#[test]
fn xy_is_in_bond_lengths_and_xy_a_in_angstrom_both_rounded_to_four_decimals() {
    let bl = scene(
        "CCO",
        r#"[{"op":"atoms.xy","atoms":[0,2],"xy":[[1.23456,-2],[3,4.00004]]}]"#,
    );
    let a = scene(
        "CCO",
        r#"[{"op":"atoms.xy","atoms":[0,2],"xy_a":[[1.85184,-3],[4.5,6.00006]]}]"#,
    );
    assert_eq!(xy(&bl), xy(&a));
    let p = xy(&a);
    assert_eq!(p[0], [1.8518, -3.0]);
    assert_eq!(p[2], [4.5, 6.0001]);
    assert_eq!(p[1], xy(&scene("CCO", "[]"))[1]);
}

#[test]
fn apply_then_undo_returns_the_identical_document() {
    let edits = [
        (vec![0usize], r#"[[0.5,0.25]]"#),
        (vec![2, 0, 1], r#"[[9.99999,-3.33333],[0,0],[1e-5,2]]"#),
        (vec![1, 1], r#"[[1,1],[2,2]]"#),
    ];
    for (atoms, pts) in edits {
        let before = draw_json(&request("CCO", "molfile", "[]")).unwrap();
        let b = xy(&scene("CCO", "[]"));
        let ids: Vec<String> = atoms.iter().map(usize::to_string).collect();
        let op = format!(
            "[{{\"op\":\"atoms.xy\",\"atoms\":[{}],\"xy_a\":{pts}}}]",
            ids.join(",")
        );
        let after = draw_json(&request("CCO", "molfile", &op)).unwrap();
        assert_ne!(before, after);
        let undone = draw_json(&request(&after, "molfile", &inverse(&b, &atoms))).unwrap();
        assert_eq!(undone, before, "{op}");
    }
}

#[test]
fn bad_operations_are_refused_with_their_reason() {
    let cases = [
        (r#"[{"op":"atoms.xy","atoms":[],"xy":[]}]"#, "missing_field"),
        (r#"[{"op":"atoms.xy","atoms":[0]}]"#, "missing_field"),
        (
            r#"[{"op":"atoms.xy","atoms":[0],"xy":[[0,0]],"xy_a":[[0,0]]}]"#,
            "units_mixed",
        ),
        (
            r#"[{"op":"atoms.xy","atoms":[0],"xy_a":[[0,0,0]]}]"#,
            "bad_field",
        ),
        (
            r#"[{"op":"atoms.xy","atoms":[0,1],"xy":[[0,0]]}]"#,
            "xy_length",
        ),
        (
            r#"[{"op":"atoms.xy","atoms":[9],"xy":[[0,0]]}]"#,
            "unknown_atom",
        ),
        (r#"[{"op":"atoms.xy","atoms":[0],"xy":[[0]]}]"#, "bad_field"),
        (
            r#"[{"op":"atoms.xy","atoms":[0],"xy":[["a",0]]}]"#,
            "bad_field",
        ),
        (
            r#"[{"op":"atoms.xy","atoms":[0],"xy":[[0,0]],"dx":1}]"#,
            "unknown_field",
        ),
    ];
    for (edit, why) in cases {
        let e = failure(edit);
        assert_eq!((e.key, reason(&e)), ("err.mol.draw.edit", why), "{edit}");
    }
}

#[test]
fn a_non_finite_number_is_refused() {
    // 1e999 is read as infinity
    let e = failure(r#"[{"op":"atoms.xy","atoms":[0],"xy":[[1e999,0]]}]"#);
    assert_eq!(reason(&e), "xy_not_finite");
}
