//! `mol ecosar`: the bytes of `tests/dati/ecosar.json` (also checked by the app route and the molkit `.wasm`, tests/test_ecosar_wasm.py), the notes on standard error and the exit codes of the help.

use crate::{execute, Outcome};

fn run(a: &[&str]) -> Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn path(rel: &str) -> String {
    format!("{}/../../tests/dati/{rel}", env!("CARGO_MANIFEST_DIR"))
}

fn text(o: &Outcome) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn the_input_list_is_plain_text_and_the_left_out_rows_go_to_standard_error() {
    let o = run(&["mol", "ecosar", &path("ecosar_structures.csv")]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(text(&o), "ID,SMILES\nTP1,CCO\nTP2,c1ccccc1O\ns7,CCCC\n");
    assert_eq!(o.stderr, "note: line 4 left out (no_smiles)\nnote: line 5 left out (bad_smiles)\nnote: line 6 left out (duplicate_id)\n");
    let j = run(&["mol", "ecosar", &path("ecosar_structures.csv"), "--json"]);
    let v: serde_json::Value = serde_json::from_str(&text(&j)).unwrap();
    assert_eq!(
        (v["format"].as_str(), v["kept"].as_i64()),
        (Some("ecosar-input/1"), Some(3))
    );
}

#[test]
fn the_results_give_ecosar_1_or_the_table() {
    let r = path("ecosar_output.csv");
    let j = run(&["mol", "ecosar", "--read", &r]);
    assert_eq!(j.code, 0, "{}", j.stderr);
    let v: serde_json::Value = serde_json::from_str(&text(&j)).unwrap();
    assert_eq!(v["format"], "ecosar/1");
    assert_eq!(v["structures"][0]["acute_mg_l"], 2300.0);
    let t = run(&[
        "mol",
        "ecosar",
        "--read",
        &r,
        "--table",
        &path("ecosar_table.csv"),
    ]);
    assert!(
        text(&t).starts_with("Feature,mz,rt,ecosar_acute_mg_l_pred,"),
        "{}",
        text(&t)
    );
    assert!(
        t.stderr.contains("note: result id s7 is not in the table"),
        "{}",
        t.stderr
    );
    let both = run(&[
        "mol",
        "ecosar",
        "--read",
        &r,
        "--table",
        &path("ecosar_table.csv"),
        "--json",
    ]);
    let v: serde_json::Value = serde_json::from_str(&text(&both)).unwrap();
    assert!(v["table"].as_str().unwrap().contains("TP9,120.1,5.0,,,\n"));
}

#[test]
fn exit_codes_are_the_ones_the_help_lists() {
    assert_eq!(run(&["mol", "ecosar", "/nonexistent/s.csv"]).code, 4);
    assert_eq!(
        run(&["mol", "ecosar", "--read", "/nonexistent/r.csv"]).code,
        4
    );
    assert_eq!(run(&["mol", "ecosar", "--bogus"]).code, 2);
    assert_eq!(run(&["mol", "ecosar"]).code, 2);
    assert_eq!(
        run(&["mol", "ecosar", &path("ecosar_table.csv")]).code,
        2,
        "no SMILES column"
    );
    assert_eq!(
        run(&[
            "mol",
            "ecosar",
            &path("ecosar_structures.csv"),
            "--out",
            "/nonexistent/dir/x"
        ])
        .code,
        6
    );
}
