//! `table row --traces --dry-run` (`row_traces_plan/1`): the ids and the indexes of a set from the table alone. The plan opens no `.mzidx` (garbage indexes
//! still plan, while the run refuses them), names a missing one with exit 4, and its estimate covers the real file. Synthetic data only.

use mzlab_core::json::{parse, Value};

use super::tests::{case, p, run};

fn a(args: &[&str]) -> Vec<String> {
    ["table", "row"]
        .iter()
        .chain(args)
        .map(|s| s.to_string())
        .collect()
}

fn ids(v: &Value) -> Vec<f64> {
    v.get("ids")
        .unwrap()
        .arr()
        .iter()
        .map(|x| x.f64().unwrap())
        .collect()
}

#[test]
fn the_plan_names_the_set_and_its_estimate_covers_the_file() {
    let c = case("dryplan");
    let (t, s, idx) = (p(&c, "t.mzfeat"), p(&c, "samples.json"), p(&c, "idx"));
    let base = ["--id", "all", "--samples", &s, "--traces", "--index", &idx];
    let (code, set, err) = run(&a(&[&[&t[..]], &base[..]].concat()));
    assert_eq!(code, 0, "{err}");
    let out_path = p(&c, "t.mztraces");
    let dry = [&[&t[..]], &base[..], &["--dry-run", "--out", &out_path]].concat();
    let (code, plan, err) = run(&a(&dry));
    assert_eq!(code, 0, "{err}");
    assert!(
        !std::path::Path::new(&out_path).exists(),
        "a dry run writes nothing"
    );
    let v = parse(plan.as_bytes()).unwrap();
    let head = parse(set.lines().next().unwrap().as_bytes()).unwrap();
    assert_eq!(v.get("schema").unwrap().str(), Some("row_traces_plan/1"));
    for k in ["table_sha256", "ppm", "rows"] {
        assert_eq!(v.get(k), head.get(k), "{k}");
    }
    assert_eq!(ids(&v), ids(&head));
    assert!(v.get("missing").unwrap().arr().is_empty());
    let idxs = v.get("indexes").unwrap().arr();
    assert_eq!(idxs.len(), 2);
    let on_disk = std::fs::metadata(c.dir.join("idx/s_t0.mzidx"))
        .unwrap()
        .len();
    assert_eq!(idxs[0].get("bytes").unwrap().f64(), Some(on_disk as f64));
    let est = v.get("est_bytes").unwrap().f64().unwrap();
    assert!(est >= set.len() as f64, "{est} < {}", set.len());
    let schema =
        parse(include_str!("../../../docs/schemi/row_traces_plan-1.json").as_bytes()).unwrap();
    let keys = |v: &Value| v.entries().iter().map(|e| e.0.clone()).collect::<Vec<_>>();
    assert_eq!(keys(&v), keys(schema.get("properties").unwrap()));
    let _ = std::fs::remove_dir_all(&c.dir);
}

#[test]
fn the_plan_reads_no_index_and_names_a_missing_one() {
    let c = case("dryread");
    let (t, idx) = (p(&c, "t.mzfeat"), p(&c, "idx"));
    // indexes that cannot be read: the run refuses them, the plan only takes their size
    std::fs::write(c.dir.join("idx/s_t0.mzidx"), b"not an index").unwrap();
    std::fs::write(c.dir.join("idx/s_t10.mzidx"), b"neither").unwrap();
    let set = ["--id", "all", "--traces", "--index", &idx];
    assert_ne!(run(&a(&[&[&t[..]], &set[..]].concat())).0, 0);
    let (code, plan, err) = run(&a(&[&[&t[..]], &set[..], &["--dry-run"]].concat()));
    assert_eq!(code, 0, "{err}");
    let v = parse(plan.as_bytes()).unwrap();
    let sizes: Vec<_> = v
        .get("indexes")
        .unwrap()
        .arr()
        .iter()
        .map(|x| x.get("bytes").unwrap().f64())
        .collect();
    assert_eq!(sizes, [Some(12.0), Some(7.0)]);
    // a missing index: exit 4 as the run; the answer is always JSON, so the plan naming it rides as `report` of the error/1
    std::fs::remove_file(c.dir.join("idx/s_t10.mzidx")).unwrap();
    // the path the run would open: neither `STEM.mzidx` nor `NAME.mzidx` is there, so the last tried
    let gone = c.dir.join("idx/s_t10.mzML.mzidx").display().to_string();
    let (code, doc, _) = run(&a(&[&[&t[..]], &set[..], &["--dry-run"]].concat()));
    assert_eq!(code, 4);
    let e = parse(doc.as_bytes()).unwrap();
    assert_eq!(e.get("schema").unwrap().str(), Some("error/1"));
    let v = e.get("report").unwrap();
    assert_eq!(v.get("schema").unwrap().str(), Some("row_traces_plan/1"));
    assert_eq!(
        v.get("missing").unwrap().arr()[0].str(),
        Some(gone.as_str())
    );
    assert_eq!(
        v.get("indexes").unwrap().arr()[1].get("bytes"),
        Some(&Value::Null)
    );
    // --dry-run is for --traces
    assert_eq!(run(&a(&[&t, "--id", "1", "--dry-run"])).0, 2);
    let _ = std::fs::remove_dir_all(&c.dir);
}
