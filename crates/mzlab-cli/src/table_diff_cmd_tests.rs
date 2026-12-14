//! `mzlab-cli table diff` through `execute`: the bytes of the engine golden (`mzlab-feat/tests/data/tablediff`), the CSV, the parameters as `--set`,
//! the counts on stderr, and one exit code per kind of failure.

use std::path::Path;

fn data(n: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../mzlab-feat/tests/data/tablediff")
        .join(n)
        .to_string_lossy()
        .into_owned()
}

fn go(extra: &[&str]) -> crate::Outcome {
    let mut a: Vec<String> = vec!["table".into(), "diff".into()];
    a.extend(extra.iter().map(|s| s.to_string()));
    crate::execute(&a)
}

#[test]
fn the_golden_bytes_come_out_in_json_and_csv() {
    let (a, b, s) = (data("a.mzfeat"), data("b.mzfeat"), data("samples.json"));
    let o = go(&[&a, &b, "--samples", &s, "--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let want = std::fs::read_to_string(data("tablediff.json")).unwrap() + "\n";
    assert_eq!(String::from_utf8(o.stdout).unwrap(), want);
    assert!(
        o.stderr
            .contains("9 rows in A, 9 in B -> kept 1, moved 1, gained 1, lost 1"),
        "{}",
        o.stderr
    );
    assert!(
        o.stderr
            .contains("5 ppm (at least 0.002 Da), RT within 0.1 min"),
        "{}",
        o.stderr
    );
    let o = go(&[
        &a,
        &b,
        "--samples",
        &s,
        "--format",
        "csv",
        "--set",
        "list_kept=1",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, std::fs::read(data("tablediff.csv")).unwrap());
}

#[test]
fn each_failure_has_its_exit_code() {
    let (a, b) = (data("a.mzfeat"), data("b.mzfeat"));
    let code = |extra: &[&str]| go(extra).code;
    assert_eq!(code(&[&a]), 2, "one table");
    assert_eq!(code(&[&a, &b, "--set", "nope=1"]), 2, "unknown parameter");
    assert_eq!(code(&[&a, &b, "--format", "tsv"]), 2);
    assert_eq!(code(&[&a, &b, "--json", "--format", "csv"]), 2);
    assert_eq!(code(&[&a, &b, "--format", "csv", "--json"]), 2);
    assert_eq!(code(&[&a, &b, "--format", "json", "--json"]), 0);
    assert_eq!(
        code(&[&a, &b, "--out", &a]),
        2,
        "an input is never overwritten"
    );
    assert_eq!(code(&[&a, "missing.mzfeat"]), 4);
    assert_eq!(code(&[&a, &data("samples.json")]), 4, "not a table");
    let other = data("../polpair/pos.mzfeat");
    let o = go(&[&a, &other, "--json"]);
    assert_eq!(o.code, 1, "{}", o.stderr);
    assert!(String::from_utf8_lossy(&o.stdout).contains("err.tablediff.files"));
    assert_eq!(code(&[&a, &other, "--set", "allow_other_files=1"]), 0);
}
