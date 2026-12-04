//! `mzlab-cli table kinetics` on a synthetic table: the bytes are those of the engine function the app and the site call, samples proposed or given, the exit codes (2, 4, 5) are
//! pinned, the keys are those of the schema, and the task words find the command. Synthetic data only.

use std::path::PathBuf;

use mzlab_feat::store::Slice;
use mzlab_ops::run::table::core;

use crate::execute;
use crate::tests::{mzml, page_table};

fn run(args: &[&str]) -> (u8, String, String) {
    let all: Vec<String> = ["table", "kinetics"]
        .iter()
        .chain(args)
        .map(|s| s.to_string())
        .collect();
    let o = execute(&all);
    (o.code, String::from_utf8(o.stdout).unwrap(), o.stderr)
}

fn call(args: &[&str]) -> (u8, String) {
    let all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let o = execute(&all);
    (o.code, String::from_utf8(o.stdout).unwrap())
}

struct Case {
    dir: PathBuf,
    table: Vec<u8>,
    samples: String,
}

fn case(tag: &str) -> Case {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_kinetics_{tag}_{}", std::process::id()));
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
fn the_series_is_the_bytes_of_the_engine_and_name_the_table() {
    let c = case("bytes");
    let id = first_id(&c);
    let want = core::kinetics_json(
        &mut Slice(&c.table),
        c.table.len() as u64,
        &c.samples,
        id,
        "t.mzfeat",
    )
    .unwrap();
    assert!(want.starts_with("{\"schema\":\"kin-series/1\""));
    let (code, out, err) = run(&[
        &p(&c, "t.mzfeat"),
        "--id",
        &id.to_string(),
        "--samples",
        &p(&c, "samples.json"),
    ]);
    assert_eq!((code, out), (0, format!("{want}\n")), "{err}");
    assert_eq!(err, "");
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn without_samples_they_are_proposed_and_noted_on_stderr() {
    let c = case("prop");
    let id = first_id(&c).to_string();
    let (code, out, err) = run(&[&p(&c, "t.mzfeat"), "--id", &id]);
    assert_eq!(code, 0, "{err}");
    assert!(err.starts_with("note.table.kinetics.samples:"), "{err}");
    let (_, given, _) = run(&[
        &p(&c, "t.mzfeat"),
        "--id",
        &id,
        "--samples",
        &p(&c, "samples.json"),
    ]);
    assert_eq!(out, given);
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn the_exit_codes_are_pinned() {
    let c = case("exit");
    let t = p(&c, "t.mzfeat");
    let (code, out, err) = run(&[&t, "--id", "4000000"]);
    assert_eq!(code, 5, "{err}");
    assert!(out.contains("\"error_key\":\"error.rowNotFound\""), "{out}");
    for args in [vec![t.as_str()], vec![&t, "--id", "x"], vec!["--id", "1"]] {
        assert_eq!(run(&args).0, 2, "{args:?}");
    }
    assert_eq!(run(&[&p(&c, "none.mzfeat"), "--id", "1"]).0, 4);
    let id = first_id(&c).to_string();
    assert_eq!(
        run(&[&t, "--id", &id, "--out", &p(&c, "no/such/out.json")]).0,
        6
    );
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn the_keys_are_those_of_the_schema() {
    use mzlab_core::json::{parse, Value};
    let c = case("keys");
    let id = first_id(&c).to_string();
    let (code, out, err) = run(&[
        &p(&c, "t.mzfeat"),
        "--id",
        &id,
        "--samples",
        &p(&c, "samples.json"),
    ]);
    assert_eq!(code, 0, "{err}");
    let keys = |v: &Value| v.entries().iter().map(|e| e.0.clone()).collect::<Vec<_>>();
    let doc = parse(out.as_bytes()).unwrap();
    let schema = parse(include_str!("../../../docs/schemi/kin_series-1.json").as_bytes()).unwrap();
    assert_eq!(keys(&doc), keys(schema.get("properties").unwrap()));
    assert_eq!(doc.get("conditions").unwrap().arr().len() >= 1, true);
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn the_task_words_find_the_command() {
    for q in [
        "kinetics of one feature over time",
        "area and height of a feature per condition",
        "replicates mean and sd of a feature",
    ] {
        let (code, out) = call(&["commands", "--find", q, "--json"]);
        assert_eq!(code, 0);
        let v = mzlab_core::json::parse(out.as_bytes()).unwrap();
        let top: Vec<&str> = v
            .get("matches")
            .unwrap()
            .arr()
            .iter()
            .take(3)
            .filter_map(|m| m.get("name").and_then(|n| n.str()))
            .collect();
        assert!(top.contains(&"table kinetics"), "{q:?}: {top:?}");
    }
}
