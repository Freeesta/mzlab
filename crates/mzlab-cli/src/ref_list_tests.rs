//! Tests of `db ref-list` on synthetic CSV files.

use crate::execute;

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn file(csv: &str) -> String {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("mzlab_ref_list_{}_{n}.csv", std::process::id()));
    std::fs::write(&p, csv).unwrap();
    p.to_str().unwrap().to_string()
}

#[test]
fn the_output_is_the_core_answer_byte_for_byte() {
    let csv = "mz;name\n100.1;A\n";
    let o = run(&["db", "ref-list", &file(csv), "--name", "L"]);
    assert_eq!(o.code, 0);
    let body = r#"{"csv":"mz;name\n100.1;A\n","name":"L"}"#;
    let want = mzlab_core::reflist::route(body).unwrap();
    assert_eq!(String::from_utf8(o.stdout).unwrap(), format!("{want}\n"));
}

#[test]
fn row_errors_exit_one_and_keep_the_good_rows() {
    let o = run(&["db", "ref-list", &file("mz,name\n100.1,A\nbad,B\n")]);
    assert_eq!(o.code, 1);
    let t = String::from_utf8(o.stdout).unwrap();
    assert!(
        t.contains("\"line\":3") && t.contains("err.reflist.mz") && t.contains("\"name\":\"A\""),
        "{t}"
    );
}

#[test]
fn match_finds_the_number_in_the_list() {
    let o = run(&[
        "db",
        "ref-list",
        &file("mz,name\n100.1,A\n"),
        "--match",
        "100.1005",
        "--set",
        "unit=ppm",
        "--set",
        "tol=10",
    ]);
    assert_eq!(o.code, 0);
    let t = String::from_utf8(o.stdout).unwrap();
    assert!(
        t.contains("\"match\":{\"schema\":\"reflist-match/1\"") && t.contains("\"i\":0"),
        "{t}"
    );
}

#[test]
fn usage_and_unreadable_file() {
    assert_eq!(run(&["db", "ref-list"]).code, 2);
    assert_eq!(run(&["db", "ref-list", "/nonexistent/x.csv"]).code, 4);
}

#[test]
fn builtin_lists_say_their_source_and_licence_and_the_ions_of_one() {
    let o = run(&["db", "ref-list", "--builtin"]);
    assert_eq!(o.code, 0);
    let v = mzlab_core::json::parse(&o.stdout).unwrap();
    assert_eq!(
        v.get("schema").and_then(|s| s.str()),
        Some("reflist-builtin/1")
    );
    let lists = v.get("lists").unwrap().arr();
    let ids: Vec<&str> = lists
        .iter()
        .filter_map(|l| l.get("id").and_then(|s| s.str()))
        .collect();
    assert_eq!(ids, ["keller", "pesticides", "additives", "environment"]);
    assert!(lists.iter().all(|l| !l
        .get("license")
        .and_then(|s| s.str())
        .unwrap_or("")
        .is_empty()));
    let cal: Vec<bool> = lists
        .iter()
        .filter_map(|l| l.get("calibration").and_then(|b| b.bool()))
        .collect();
    assert_eq!(cal, [true, false, false, false]);
    assert!(!v.get("links").unwrap().arr().is_empty());
    let one = run(&["db", "ref-list", "--builtin", "--list", "additives"]);
    assert_eq!(one.code, 0);
    let l = mzlab_core::json::parse(&one.stdout).unwrap();
    assert!(!l
        .get("list")
        .unwrap()
        .get("items")
        .unwrap()
        .arr()
        .is_empty());
    assert_eq!(
        run(&["db", "ref-list", "--builtin", "--list", "nope"]).code,
        2
    );
}

#[test]
fn builtin_is_a_mode_only_where_it_is_not_the_value_of_another_option() {
    let w = |a: &[&str]| super::wants_builtin(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert!(w(&["--builtin"]) && w(&["--builtin", "--list", "additives"]));
    assert!(w(&["--out", "--name", "--builtin"]));
    assert!(!w(&["x.csv", "--name", "--builtin"]));
    assert!(!w(&["x.csv", "--out", "--builtin"]));
}

#[test]
fn review_reads_the_unit_and_names_a_row_that_needs_one() {
    let csv = "id,name,mz,rt (s)\nT1,A,100.1,90\nT2,B,200.2,x\n";
    let o = run(&["db", "ref-list", &file(csv), "--set", "review=1"]);
    assert_eq!(o.code, 1);
    let t = String::from_utf8(o.stdout).unwrap();
    assert!(
        t.contains("\"review\":true")
            && t.contains("\"rt_min\":1.5")
            && t.contains("\"id\":\"T2\""),
        "{t}"
    );
    assert!(t.contains("err.reflist.rt\""), "{t}");
}
