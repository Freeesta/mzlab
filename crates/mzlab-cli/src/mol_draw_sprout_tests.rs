//! `mzlab-cli mol draw --set edit=` with `sprout`: the engine bytes, and the reason of a bad one.

use crate::execute;

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn mol_draw_edit_sprout_gives_the_engine_bytes_and_a_bad_one_exits_with_its_reason() {
    let spec = "smiles:CCO";
    let set = r#"[{"op":"sprout","atom":2,"el":"N","o":2,"x":3,"y":1}]"#;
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
    let engine = mzlab_feat::chem::draw::draw_json(&req.0).unwrap();
    assert_eq!(String::from_utf8(o.stdout).unwrap().trim_end(), engine);
    assert!(engine.contains(r#""x_a":4.5,"y_a":1.5"#), "{engine}");
    let bad = r#"[{"op":"sprout","atom":9,"el":"O"}]"#;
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
