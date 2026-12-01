//! `mzlab-cli mol draw --set edit=` with the lists of `atom.set` and `bond.set`: the engine bytes, and the reason of a bad one.

use crate::execute;

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn text(o: &crate::Outcome) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn mol_draw_edit_set_lists_give_the_engine_bytes_and_a_bad_one_exits_with_its_reason() {
    let spec = "smiles:CCO";
    let set =
        r#"[{"op":"atom.set","ids":[0,2],"iso":13},{"op":"bond.set","bonds":[[0,1],[2,1]],"o":2}]"#;
    let o = run(&[
        "mol",
        "draw",
        spec,
        "--json",
        "--set",
        &format!("edit={set}"),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let mut req = mzlab_core::json::Out::default();
    req.raw("{\"spec\":")
        .str(spec)
        .raw(",\"format\":\"scene\",\"edit\":")
        .str(set)
        .raw("}");
    assert_eq!(
        text(&o).trim_end(),
        mzlab_feat::chem::draw::draw_json(&req.0).unwrap()
    );
    let bad = r#"[{"op":"atom.set","ids":[0,9],"iso":13}]"#;
    let o = run(&[
        "mol",
        "draw",
        spec,
        "--json",
        "--set",
        &format!("edit={bad}"),
    ]);
    assert_ne!(o.code, 0);
    assert!(o.stderr.contains("unknown_atom"), "{}", o.stderr);
}
