//! `mzlab-cli table tag` on a synthetic table: edits go to the document beside the table (never the `.mzfeat`), the bytes are those of the engine route the app and
//! the site call, undo and --dry-run, the exit codes (2, 3, 4, 5, 6) are pinned. Synthetic data only.

use std::path::PathBuf;

use mzlab_feat::store::Slice;
use mzlab_ops::run::table::core;

use crate::execute;
use crate::tests::{mzml, page_table};

fn run(args: &[&str]) -> (u8, String, String) {
    let all: Vec<String> = ["table", "tag"]
        .iter()
        .chain(args)
        .map(|s| s.to_string())
        .collect();
    let o = execute(&all);
    (o.code, String::from_utf8(o.stdout).unwrap(), o.stderr)
}

struct Case {
    dir: PathBuf,
    table: Vec<u8>,
    samples: String,
}

fn case(tag: &str) -> Case {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_tag_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let files = vec![
        ("s_t0.mzML".to_string(), mzml(0.0)),
        ("s_t10.mzML".to_string(), mzml(10.0)),
    ];
    let (table, inputs) = page_table(&files, "");
    std::fs::write(dir.join("t.mzfeat"), &table).unwrap();
    let list = inputs
        .iter()
        .map(|(n, s)| format!("{{\"name\":\"{n}\",\"sha256\":\"{s}\"}}"))
        .collect::<Vec<_>>()
        .join(",");
    let samples = core::samples_json(&format!("{{\"files\":[{list}]}}")).unwrap();
    std::fs::write(dir.join("samples.json"), &samples).unwrap();
    Case {
        dir,
        table,
        samples,
    }
}

fn p(c: &Case, f: &str) -> String {
    c.dir.join(f).to_string_lossy().into_owned()
}

fn first_id(c: &Case) -> u32 {
    let v = mzlab_core::json::parse(
        core::view_json(&mut Slice(&c.table), c.table.len() as u64, &c.samples, "")
            .unwrap()
            .as_bytes(),
    )
    .unwrap();
    v.get("rows").unwrap().arr()[0].f64().unwrap() as u32
}

#[test]
fn an_edit_writes_the_document_beside_the_table_with_the_bytes_of_the_engine() {
    let c = case("edit");
    let (t, id) = (p(&c, "t.mzfeat"), first_id(&c));
    let ids = id.to_string();
    let req = format!(r#"{{"actor":"agent","doc":"","id":{id},"op":"add","word":"TP?"}}"#);
    let want =
        core::tags_json(&mut Slice(&c.table), c.table.len() as u64, &c.samples, &req).unwrap();
    assert!(
        want.contains(r#""tags":{"#) && want.contains("TP?"),
        "{want}"
    );
    let (code, out, err) = run(&[
        &t,
        "--id",
        &ids,
        "--add",
        "TP?",
        "--actor",
        "agent",
        "--samples",
        &p(&c, "samples.json"),
    ]);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (0, "", ""),
        "an edit prints nothing: the document is written"
    );
    assert_eq!(
        std::fs::read_to_string(p(&c, "t.tags.json")).unwrap(),
        format!("{want}\n")
    );
    // the table is never touched
    assert_eq!(std::fs::read(&t).unwrap(), c.table);
    // --list prints it, a second add changes nothing, remove and undo walk back
    let (code, listed, _) = run(&[&t, "--list"]);
    assert_eq!((code, listed.as_str()), (0, format!("{want}\n").as_str()));
    assert_eq!(
        run(&[&t, "--id", &ids, "--add", "TP?", "--actor", "agent"]).0,
        0
    );
    assert_eq!(
        std::fs::read_to_string(p(&c, "t.tags.json")).unwrap(),
        format!("{want}\n")
    );
    assert_eq!(run(&[&t, "--id", &ids, "--remove", "TP?"]).0, 0);
    let after = std::fs::read_to_string(p(&c, "t.tags.json")).unwrap();
    assert!(
        after.contains(r#""tags":{}"#) && after.matches("\"op\"").count() == 2,
        "{after}"
    );
    assert_eq!(run(&[&t, "--undo"]).0, 0);
    assert_eq!(
        std::fs::read_to_string(p(&c, "t.tags.json")).unwrap(),
        format!("{want}\n")
    );
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn a_dry_run_prints_and_writes_nothing_and_out_redirects() {
    let c = case("dry");
    let (t, id) = (p(&c, "t.mzfeat"), first_id(&c).to_string());
    let (code, out, _) = run(&[&t, "--id", &id, "--add", "check", "--dry-run"]);
    assert_eq!(code, 0);
    assert!(
        out.contains(r#""word":"check""#) && out.contains(r#""actor":"user""#),
        "{out}"
    );
    assert!(!c.dir.join("t.tags.json").exists());
    let o = p(&c, "other.json");
    assert_eq!(run(&[&t, "--id", &id, "--add", "check", "--out", &o]).0, 0);
    assert_eq!(std::fs::read_to_string(&o).unwrap(), out);
    assert!(!c.dir.join("t.tags.json").exists());
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn the_exit_codes_are_pinned() {
    let c = case("exit");
    let (t, id) = (p(&c, "t.mzfeat"), first_id(&c).to_string());
    for args in [
        vec![t.as_str()],
        vec![&t, "--list", "--undo"],
        vec![&t, "--add", "x"],
        vec![&t, "--id", &id, "--list"],
        vec![&t, "--id", "x", "--add", "y"],
        vec!["--list"],
    ] {
        assert_eq!(run(&args).0, 2, "{args:?}");
    }
    let (code, _, err) = run(&[&t, "--id", &id, "--add", "two words"]);
    assert_eq!(code, 3);
    assert!(err.contains("err.tags.word"), "{err}");
    assert_eq!(
        run(&[&t, "--id", &id, "--add", "x", "--actor", "robot"]).0,
        3
    );
    let bad = p(&c, "bad.json");
    std::fs::write(&bad, "{}").unwrap();
    let (code, _, err) = run(&[&t, "--list", "--tags", &bad]);
    assert_eq!(code, 3);
    assert!(err.contains("err.tags.read"), "{err}");
    assert_eq!(run(&[&p(&c, "none.mzfeat"), "--list"]).0, 4);
    assert_eq!(
        run(&[&t, "--list", "--tags", &p(&c, "none.json")]).0,
        4,
        "a named document that is missing"
    );
    assert_eq!(run(&[&t, "--id", "4000000", "--add", "x"]).0, 5);
    assert_eq!(
        run(&[
            &t,
            "--id",
            &id,
            "--add",
            "x",
            "--out",
            &p(&c, "no/such/out.json")
        ])
        .0,
        6
    );
    let _ = std::fs::remove_dir_all(&c.dir);
}
