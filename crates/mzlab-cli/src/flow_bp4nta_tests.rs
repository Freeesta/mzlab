//! `flow bp4nta` from the command line: the sheet of the synthetic record, its CSV, the PFAS rows of a pfas/1 document, and the exit code of each refusal.

const RECORD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/data/mzrun/record.mzrun.json"
);
const PRESET: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/data/mzrun/preset.mzrun.json"
);

fn cli(args: &[&str]) -> crate::Outcome {
    crate::execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn tmp(name: &str, body: &str) -> String {
    let d = std::env::temp_dir().join(format!("mzlab-bp4nta-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(name);
    std::fs::write(&p, body).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn the_sheet_is_the_engine_text_and_the_csv_its_rows() {
    let o = cli(&["flow", "bp4nta", RECORD]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let rec = std::fs::read(RECORD).unwrap();
    let i = mzlab_core::bp4nta::Inputs {
        record: &rec,
        pfas: None,
        notes: None,
        min_fragments: 2,
    };
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        mzlab_core::bp4nta::sheet_text(&i).unwrap() + "\n"
    );
    let c = cli(&["flow", "bp4nta", RECORD, "--format", "csv"]);
    assert!(String::from_utf8(c.stdout)
        .unwrap()
        .starts_with("section,category,subcategory,id,status,value,note\nMethods,Study Design,"));
}

#[test]
fn pfas_rows_and_notes_come_through_the_options() {
    let pfas = tmp(
        "p.json",
        r#"{"format":"pfas/1","features":[{"id":"7","mz":350.5,"rt":6.0,"formula":"C7F13O2","candidates":1,"ms2":{"fragments":[{"id":"CF3"},{"id":"C3F7"}],"losses":[],"cf2_pairs":1}}]}"#,
    );
    let notes = tmp("n.json", r#"{"instrument":"invented Q-TOF"}"#);
    let o = cli(&[
        "flow", "bp4nta", RECORD, "--pfas", &pfas, "--fields", &notes, "--json",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["pfas"]["rows"][0]["pfas_level"], "4");
    let strict = cli(&[
        "flow",
        "bp4nta",
        RECORD,
        "--pfas",
        &pfas,
        "--min-fragments",
        "3",
    ]);
    let v: serde_json::Value = serde_json::from_slice(&strict.stdout).unwrap();
    assert!(v["pfas"]["rows"][0]["pfas_level"].is_null());
    assert_eq!(v["pfas"]["params"]["min_fragments"], 3);
}

#[test]
fn each_refusal_has_its_exit_code() {
    let bad_note = tmp("bad.json", r#"{"column":"x"}"#);
    for (args, code) in [
        (vec!["flow", "bp4nta"], 2),
        (vec!["flow", "bp4nta", RECORD, "--min-fragments", "two"], 2),
        (
            vec!["flow", "bp4nta", RECORD, "--json", "--format", "csv"],
            2,
        ),
        (vec!["flow", "bp4nta", "/nonexistent/r.json"], 4),
        (vec!["flow", "bp4nta", PRESET], 4),
        (vec!["flow", "bp4nta", RECORD, "--fields", &bad_note], 4),
        (
            vec!["flow", "bp4nta", RECORD, "--out", "/nonexistent/dir/x.json"],
            6,
        ),
    ] {
        let o = cli(&args);
        assert_eq!(o.code, code, "{args:?}: {}", o.stderr);
    }
}
