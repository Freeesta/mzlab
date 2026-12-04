//! ECOSAR by file exchange: the input list, the result reader and the table join on synthetic files (`tests/dati/ecosar_*.csv`).
use mzlab_core::json::{parse, Out};
use mzlab_feat::hypo::ecosar_io::ecosar_text;

fn file(n: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../tests/dati/{n}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn ask(k: &str, v: &str) -> String {
    let mut o = Out::default();
    o.raw("{").str(k).raw(":").str(v).raw("}");
    ecosar_text(&o.0).unwrap()
}

#[test]
fn the_input_list_logs_what_it_leaves_out() {
    let j = parse(ask("structures", &file("ecosar_structures.csv")).as_bytes()).unwrap();
    assert_eq!(j.get("kept").unwrap().f64(), Some(3.0));
    assert_eq!(
        j.get("input").unwrap().str(),
        Some("ID,SMILES\nTP1,CCO\nTP2,c1ccccc1O\ns7,CCCC\n")
    );
    let why: Vec<_> = j
        .get("skipped")
        .unwrap()
        .arr()
        .iter()
        .map(|r| {
            (
                r.get("line").unwrap().f64().unwrap(),
                r.get("reason").unwrap().str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        why,
        [
            (4.0, "no_smiles"),
            (5.0, "bad_smiles"),
            (6.0, "duplicate_id")
        ]
    );
}

#[test]
fn the_lowest_values_are_the_columns_and_every_row_is_kept() {
    let j = parse(ask("read", &file("ecosar_output.csv")).as_bytes()).unwrap();
    assert_eq!(j.get("kind").unwrap().str(), Some("prediction"));
    let s = j.get("structures").unwrap().arr();
    assert_eq!(s.len(), 3);
    assert_eq!(s[0].get("acute_mg_l").unwrap().f64(), Some(2300.0));
    assert_eq!(s[0].get("chronic_mg_l").unwrap().f64(), Some(900.0));
    assert_eq!(s[0].get("endpoints").unwrap().arr().len(), 5);
    assert_eq!(s[1].get("acute_mg_l").unwrap().f64(), Some(120.5));
    assert!(s[1].get("chronic_mg_l").unwrap().is_null());
    assert_eq!(
        s[2].get("acute_basis").unwrap().str(),
        Some("Green Algae EC50 96 h, Phenols")
    );
    let sk: Vec<_> = j
        .get("skipped")
        .unwrap()
        .arr()
        .iter()
        .map(|r| r.get("reason").unwrap().str().unwrap())
        .collect();
    assert_eq!(sk, ["no_value", "no_id"]);
}

#[test]
fn the_table_gets_marked_columns_and_unmatched_ids_are_listed() {
    let mut o = Out::default();
    o.raw("{\"read\":")
        .str(&file("ecosar_output.csv"))
        .raw(",\"table\":")
        .str(&file("ecosar_table.csv"))
        .raw("}");
    let j = parse(ecosar_text(&o.0).unwrap().as_bytes()).unwrap();
    let t = j.get("table").unwrap().str().unwrap();
    assert!(t.starts_with("Feature,mz,rt,ecosar_acute_mg_l_pred,ecosar_chronic_mg_l_pred,ecosar_provenance\nTP1,47.05,1.2,2300,900,\"ECOSAR; QSAR prediction"), "{t}");
    assert!(t.ends_with("TP9,120.1,5.0,,,\n"), "{t}");
    let u: Vec<_> = j
        .get("unmatched")
        .unwrap()
        .arr()
        .iter()
        .map(|v| v.str().unwrap())
        .collect();
    assert_eq!(u, ["s7"]);
}

#[test]
fn bad_files_are_keyed_errors() {
    for (k, v, e) in [
        ("structures", "", "error.ecosar.empty"),
        ("structures", "a,b\n1,2\n", "error.ecosar.columns"),
        ("structures", "ID,SMILES\nx,\n", "error.ecosar.none"),
        ("read", "a,b\n1,2\n", "error.ecosar.columns"),
    ] {
        let mut o = Out::default();
        o.raw("{").str(k).raw(":").str(v).raw("}");
        assert_eq!(ecosar_text(&o.0).unwrap_err().key, e);
    }
    let mut o = Out::default();
    o.raw("{\"read\":")
        .str(&file("ecosar_output.csv"))
        .raw(",\"table\":\"Feature,ecosar_provenance\\nTP1,x\\n\"}");
    assert_eq!(ecosar_text(&o.0).unwrap_err().key, "error.ecosar.exists");
    let mut o = Out::default();
    o.raw("{\"read\":")
        .str(&file("ecosar_output.csv"))
        .raw(",\"table\":\"a,b\\n1,2\\n\"}");
    assert_eq!(ecosar_text(&o.0).unwrap_err().key, "error.ecosar.table_id");
}
