//! Eight inputs that used to break the agent contract (`docs/agenti/cli-agenti.md`): each answers with one `error/1` or one schema document on stdout and
//! its own exit code, never a signal, a success code on a missing file or a run that never ends. Synthetic data only.

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

fn cli(args: &[&std::ffi::OsStr], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn run(args: &[&str], dir: &Path) -> Output {
    let a: Vec<&std::ffi::OsStr> = args.iter().map(std::ffi::OsStr::new).collect();
    cli(&a, dir)
}

fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stdout)))
}

/// Two centroid MS1 scans.
fn mzml() -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "edge".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(2).unwrap();
    for i in 0..2usize {
        let s = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 0.1 * (i + 1) as f64,
            polarity: 1,
            mz: vec![200.0, 300.0, 400.0],
            intensity: vec![10.0, 20.0, 30.0],
            ..Default::default()
        };
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

#[cfg(unix)]
#[test]
fn a_non_utf8_argument_is_exit_2_with_one_error_document() {
    use std::os::unix::ffi::OsStrExt;
    let d = tempfile::tempdir().unwrap();
    let bad = std::ffi::OsStr::from_bytes(b"bad\xff\xfename.mzML");
    let o = cli(
        &[
            std::ffi::OsStr::new("file"),
            std::ffi::OsStr::new("info"),
            bad,
            std::ffi::OsStr::new("--json"),
        ],
        d.path(),
    );
    assert_eq!(o.status.code(), Some(2));
    let v = json(&o);
    assert_eq!(
        (v["schema"].as_str(), v["code"].as_i64()),
        (Some("error/1"), Some(2))
    );
    assert!(v["message"].as_str().unwrap().contains("UTF-8"));
}

#[test]
fn msn_rules_on_a_missing_file_is_exit_4() {
    let d = tempfile::tempdir().unwrap();
    let o = run(&["msn", "rules", "--json", "no/such/file"], d.path());
    assert_eq!(o.status.code(), Some(4));
    let v = json(&o);
    assert_eq!(
        (v["schema"].as_str(), v["code"].as_i64()),
        (Some("error/1"), Some(4))
    );
}

#[test]
fn msn_lib_build_of_a_non_manifest_writes_nothing_and_is_exit_2() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("CUT.mzML"), mzml()).unwrap();
    let o = run(&["msn", "lib", "build", "CUT.mzML", "--json"], d.path());
    assert_eq!(
        o.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert_eq!(json(&o)["schema"], "error/1");
    assert!(!d.path().join("CUT.json").exists());
}

#[test]
fn llm_inspect_with_nothing_readable_is_exit_4_with_the_inspection_as_report() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("g.mzML"), b"").unwrap();
    std::fs::create_dir(d.path().join("empty")).unwrap();
    for target in ["g.mzML", "empty"] {
        let o = run(&["llm", "inspect", target], d.path());
        assert_eq!(o.status.code(), Some(4), "{target}");
        assert_eq!(json(&o)["schema"], "error/1", "{target}");
    }
    let o = run(&["llm", "inspect", "g.mzML"], d.path());
    assert_eq!(json(&o)["report"]["schema"], "inspection/1");
}

#[test]
fn mol_find_answers_a_schema_document_also_when_nothing_is_found() {
    let d = tempfile::tempdir().unwrap();
    let o = run(&["mol", "find", "--json", "zzzzqq"], d.path());
    assert_eq!(o.status.code(), Some(0));
    let v = json(&o);
    assert_eq!(
        (v["schema"].as_str(), v["query"].as_str()),
        (Some("mol-find/1"), Some("zzzzqq"))
    );
    assert_eq!(v["hits"], Value::Array(vec![]));
}

#[test]
fn the_cache_flag_is_accepted_before_the_command() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.mzML"), mzml()).unwrap();
    let before = run(
        &["--cache", "c", "file", "index", "a.mzML", "--json"],
        d.path(),
    );
    assert_eq!(
        before.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&before.stderr)
    );
    let after = run(
        &["file", "index", "a.mzML", "--cache", "c", "--json"],
        d.path(),
    );
    assert_eq!(json(&before)["schema"], json(&after)["schema"]);
}

#[test]
fn estimate_notes_are_text_and_a_failed_file_is_the_same_document_for_any_count() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a.mzML"), mzml()).unwrap();
    std::fs::write(d.path().join("junk.mzML"), b"not xml").unwrap();
    let some = run(&["estimate", "a.mzML", "junk.mzML", "--json"], d.path());
    let none = run(&["estimate", "junk.mzML", "--json"], d.path());
    let fine = run(&["estimate", "a.mzML", "--json"], d.path());
    for o in [&some, &none, &fine] {
        for line in String::from_utf8_lossy(&o.stderr).lines() {
            assert!(!line.starts_with('{'), "raw JSON on stderr: {line}");
        }
    }
    assert!(String::from_utf8_lossy(&fine.stderr).contains("note: "));
    // exit 1 is one `error/1` whatever the count, the estimate rides in `report`
    for o in [&some, &none] {
        assert_eq!(o.status.code(), Some(1));
        assert_eq!(json(o)["schema"], "error/1");
        assert_eq!(json(o)["report"]["schema"], "estimate/1");
    }
}
