//! `mzlab-cli layout check`: the document of the engine, and the pinned exit codes (0 ok, 1 problems, 3 not a layout, 4 unreadable).

use crate::execute;

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn file(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_layout_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p
}

#[test]
fn a_good_layout_gives_the_bytes_of_the_engine() {
    let t = r#"{"schema":"layout/1","name":"x","panels":[{"type":"chrom"}]}"#;
    let p = file("good.json", t);
    let o = run(&["layout", "check", p.to_str().unwrap(), "--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let want = mzlab_core::viewlayout::check(t.as_bytes()).unwrap().0;
    assert_eq!(String::from_utf8(o.stdout).unwrap(), want + "\n");
}

#[test]
fn a_problem_is_exit_1_with_the_document_written() {
    let p = file(
        "bad.json",
        r#"{"schema":"layout/1","panels":[{"type":"pie"}]}"#,
    );
    let o = run(&["layout", "check", p.to_str().unwrap()]);
    assert_eq!(o.code, 1);
    assert!(String::from_utf8(o.stdout)
        .unwrap()
        .contains("layout.badType"));
}

#[test]
fn not_a_layout_is_exit_3_and_a_missing_file_is_exit_4() {
    let p = file("other.json", r#"{"schema":"other/1"}"#);
    assert_eq!(run(&["layout", "check", p.to_str().unwrap()]).code, 3);
    assert_eq!(run(&["layout", "check", "/nonexistent/x.json"]).code, 4);
    assert_eq!(run(&["layout", "check"]).code, 2);
}
