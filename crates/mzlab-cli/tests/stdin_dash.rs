//! `-` is the standard input wherever one input file is expected (`flow check -`, `quant targets --targets -`), through the real binary.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], stdin: &[u8], at: &std::path::Path) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .current_dir(at)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(stdin).unwrap();
    c.wait_with_output().unwrap()
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_stdin_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn flow_check_reads_the_plan_from_stdin_like_from_a_file() {
    let d = dir("flow");
    let bad = br#"{"format":"mzflow/2","inputs":[],"steps":[{"id":"a","step":"no.such.step@1"}]}"#;
    std::fs::write(d.join("p.json"), bad).unwrap();
    let file = run(&["flow", "check", "p.json", "--json"], b"", &d);
    let piped = run(&["flow", "check", "-", "--json"], bad, &d);
    assert_eq!(file.status.code(), piped.status.code());
    assert_ne!(
        piped.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&piped.stderr)
    );
    assert_eq!(file.stdout, piped.stdout);
}

#[test]
fn flow_check_empty_stdin_is_a_plan_error_not_a_missing_file() {
    let d = dir("flow_empty");
    let o = run(&["flow", "check", "-"], b"", &d);
    assert!(!String::from_utf8_lossy(&o.stderr).contains("No such file"));
    assert!(!d.join("-").exists());
}

#[test]
fn quant_targets_reads_the_table_from_stdin_like_from_a_file() {
    let d = dir("quant");
    std::fs::write(d.join("S.mzML"), b"").unwrap();
    let csv = b"id,mz,rt_min,rt_max\nt1,241.3,1.0,2.0\n";
    std::fs::write(d.join("t.csv"), csv).unwrap();
    let a = ["S.mzML", "--dry-run", "--json"];
    let file = run(
        &[&["quant", "targets", "--targets", "t.csv"], &a[..]].concat(),
        b"",
        &d,
    );
    let piped = run(
        &[&["quant", "targets", "--targets", "-"], &a[..]].concat(),
        csv,
        &d,
    );
    assert_eq!(
        piped.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&piped.stderr)
    );
    assert_eq!(file.stdout, piped.stdout);
}

#[test]
fn a_missing_targets_file_still_exits_4_naming_the_path() {
    let d = dir("quant_missing");
    std::fs::write(d.join("S.mzML"), b"").unwrap();
    let o = run(
        &[
            "quant",
            "targets",
            "--targets",
            "none.csv",
            "S.mzML",
            "--dry-run",
        ],
        b"",
        &d,
    );
    assert_eq!(o.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&o.stderr).contains("none.csv"));
}
