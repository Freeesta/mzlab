//! `formula.ms1@1` wired to what the plan itself makes: the `.mzfeat` table of `features.gapfill` and the `.mzidx` of `index.mzidx`. The formulas are
//! byte-identical to the ones of the CSV report and the mzML files, and a wiring the step cannot run is refused by `flow check`, not at run.

use crate::flow_align_join_tests::mzml;
use crate::flow_run_tests::{flow_run, folder, p};

const HEAD: &str = r#"{"format":"mzflow/2","inputs":[{"name":"a.mzML","type":"raw"},{"name":"b.mzML","type":"raw"},{"name":"c.mzML","type":"raw"},{"name":"samples.json","type":"samples"}],"steps":[
{"id":"idx","step":"index.mzidx@1","in":{"source":["file:a.mzML","file:b.mzML","file:c.mzML"]}},
{"id":"det","step":"features.detect@1","in":{"index":["idx.index"]},"params":{"floor":1000,"min_height":30000}},
{"id":"ali","step":"features.align@1","in":{"peaks":["det.peaks"]}},
{"id":"gap","step":"features.gapfill@1","in":{"table":"ali.table","index":["idx.index"]},"params":{"floor":1000}},
{"id":"csv","step":"export.table_csv@1","in":{"table":"gap.table","samples":"file:samples.json"}},"#;

fn plan(frm: &str) -> String {
    format!("{HEAD}\n{frm}]}}")
}

fn setup(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("mzlab_cli_wiring_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    for (f, n) in ["a", "b", "c"].iter().enumerate() {
        std::fs::write(dir.join(format!("data/{n}.mzML")), mzml(f)).unwrap();
    }
    let rows: Vec<_> = ["a", "b", "c"]
        .iter()
        .map(|n| (format!("{n}.mzML"), String::new(), String::new()))
        .collect();
    std::fs::write(
        dir.join("data/samples.json"),
        mzlab_core::samples::to_json(&mzlab_core::samples::propose(&rows)),
    )
    .unwrap();
    dir
}

fn run(dir: &std::path::Path, plan: &str) -> (u8, String, Vec<(String, Vec<u8>)>) {
    std::fs::write(dir.join("plan.json"), plan).unwrap();
    let _ = std::fs::remove_dir_all(dir.join("out"));
    let (pl, data, out) = (dir.join("plan.json"), dir.join("data"), dir.join("out"));
    let o = flow_run(&[p(&pl), "--in", p(&data), "--out", p(&out)]);
    let files = if out.is_dir() { folder(&out) } else { vec![] };
    (o.code, o.stderr, files)
}

fn file<'a>(files: &'a [(String, Vec<u8>)], name: &str) -> &'a [u8] {
    &files
        .iter()
        .find(|f| f.0 == name)
        .unwrap_or_else(|| {
            panic!(
                "{name}: {:?}",
                files.iter().map(|f| &f.0).collect::<Vec<_>>()
            )
        })
        .1
}

#[test]
fn the_table_and_the_indexes_of_the_plan_give_the_formulas_of_the_csv_and_the_mzml_files() {
    let dir = setup("same");
    let both = plan(
        r#"{"id":"frm","step":"formula.ms1@1","in":{"features":"gap.table","index":["idx.index"]}},
{"id":"ref","step":"formula.ms1@1","in":{"features":"csv.report","index":["file:a.mzML","file:b.mzML","file:c.mzML"]}}"#,
    );
    let (code, err, files) = run(&dir, &both);
    assert_eq!(code, 0, "{err}");
    let (a, b) = (file(&files, "frm.json"), file(&files, "ref.json"));
    assert_eq!(String::from_utf8_lossy(a), String::from_utf8_lossy(b));
    assert!(String::from_utf8_lossy(a).contains("\"result\""));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_page_reads_the_same_table_and_indexes_and_gives_the_bytes_of_the_cli() {
    let dir = setup("web");
    let wired = plan(
        r#"{"id":"frm","step":"formula.ms1@1","in":{"features":"gap.table","index":["idx.index"]}}"#,
    );
    let (code, err, files) = run(&dir, &wired);
    assert_eq!(code, 0, "{err}");
    let table = file(&files, "gap.mzfeat");
    let idx: Vec<Vec<u8>> = ["a", "b", "c"]
        .iter()
        .map(|n| file(&files, &format!("idx-{n}.mzidx")).to_vec())
        .collect();
    let named: Vec<(&str, &[u8])> = ["a.mzML", "b.mzML", "c.mzML"]
        .into_iter()
        .zip(&idx)
        .map(|(n, b)| (n, b.as_slice()))
        .collect();
    let p =
        mzlab_feat::flow_ms2::json_params(&crate::flow_match_web_tests::resolved(&wired, "frm"))
            .unwrap();
    let text = mzlab_feat::flow_formula_ms1::ms1_text(&p, table, &named, usize::MAX).unwrap();
    assert_eq!(text.as_bytes(), file(&files, "frm.json"));
    // a file no column names is refused with the column and the files in the error
    let e = mzlab_feat::flow_formula_ms1::ms1_text(&p, table, &named[1..], usize::MAX).unwrap_err();
    assert_eq!(e.key, "err.flow.formula.file");
    assert!(e.params.iter().any(|(k, _)| *k == "column"), "{e:?}");
    assert!(e.params.iter().any(|(k, _)| *k == "files"), "{e:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
