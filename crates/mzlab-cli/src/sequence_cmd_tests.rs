//! `mzlab-cli file sequence` on the synthetic sequence of `tests/data/sequence/` (version 66, three rows): the document, the pinned exit codes
//! and the same bytes as the engine reader.

use std::path::PathBuf;

use mzlab_core::json::parse;

use crate::execute;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/sequence/synthetic-v66.sld")
}

fn run(a: &[&str]) -> crate::Outcome {
    execute(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn gives_the_sequence_document_of_the_engine() {
    let f = fixture();
    let o = run(&["file", "sequence", f.to_str().unwrap(), "--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let text = String::from_utf8(o.stdout).unwrap();
    let bytes = std::fs::read(&f).unwrap();
    let want = mzlab_core::sequence::to_json(
        &mzlab_core::sequence::read(&bytes, "synthetic-v66.sld").unwrap(),
    );
    assert_eq!(
        text,
        want + "\n",
        "the CLI must give the bytes of the engine"
    );
    let v = parse(text.as_bytes()).unwrap();
    assert_eq!(v.get("schema").and_then(|s| s.str()), Some("sequence/1"));
    assert_eq!(v.get("rows").unwrap().arr().len(), 3);
}

#[test]
fn writes_to_a_file_with_out() {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_seq_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("a.json");
    let o = run(&[
        "file",
        "sequence",
        fixture().to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.stdout.is_empty());
    assert!(std::fs::read_to_string(&out)
        .unwrap()
        .contains("\"sequence/1\""));
}

#[test]
fn exit_codes_are_pinned() {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_seqx_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("bad.sld");
    std::fs::write(&bad, b"not a sequence at all").unwrap();
    let cut = dir.join("cut.sld");
    std::fs::write(&cut, &std::fs::read(fixture()).unwrap()[..1400]).unwrap();
    let missing = dir.join("none.sld");
    let case = |args: &[&str], code: u8, key: &str| {
        let o = run(args);
        assert_eq!(o.code, code, "{args:?}: {}", o.stderr);
        if !key.is_empty() {
            assert_eq!(
                o.error.as_ref().map(|e| e.key.as_str()),
                Some(key),
                "{args:?}"
            );
        }
    };
    case(&["file", "sequence"], 2, "err.cli.usage");
    case(&["file", "sequence", "--nope", "x.sld"], 2, "err.cli.usage");
    case(&["file", "sequence", "a.sld", "b.sld"], 2, "err.cli.usage");
    // a dash name is an option: it can never be both the input and the --out target
    case(
        &["file", "sequence", "-x.sld", "--out", "./-x.sld"],
        2,
        "err.cli.usage",
    );
    case(
        &["file", "sequence", bad.to_str().unwrap()],
        4,
        "err.file.notSld",
    );
    case(
        &["file", "sequence", cut.to_str().unwrap()],
        4,
        "err.file.sldCut",
    );
    case(
        &["file", "sequence", missing.to_str().unwrap()],
        4,
        "err.cli.file",
    );
}
