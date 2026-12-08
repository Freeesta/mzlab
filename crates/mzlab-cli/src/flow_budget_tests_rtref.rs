//! `rt_ref` of `features.align` in a series aligned in slabs (`--budget-mb` small) on the RT series of `tools/lr_synthetic.py --rt-series` (run into a
//! temp dir; skipped without python3 and numpy, failed instead when `MZLAB_GOLDEN_STRICT`, `CI` or `GITHUB_ACTIONS` is set): the slabs apply the shift
//! of each file and write the bytes of the alignment in memory, per ion and per family, and no `rt_ref` choice says `skipped`.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::flow_run_tests::{flow_run, folder, p};

/// The base chain on the four samples of the RT series, at the levels of the unit profile written as the user's own values: the series is too small to
/// measure, and the test is about the slabs of the alignment, which a measured height would shrink to nothing.
const PLAN: &str = r#"{"format":"mzflow/2","inputs":[{"name":"rts-s0.mzML","type":"raw"},{"name":"rts-s1.mzML","type":"raw"},{"name":"rts-s2.mzML","type":"raw"},{"name":"rts-s3.mzML","type":"raw"}],"steps":[
{"id":"idx","step":"index.mzidx@1","in":{"source":["file:rts-s0.mzML","file:rts-s1.mzML","file:rts-s2.mzML","file:rts-s3.mzML"]}},
{"id":"det","step":"features.detect@1","in":{"index":["idx.index"]},"params":{"floor":3000,"min_height":7000}},
{"id":"ali","step":"features.align@1","in":{"peaks":["det.peaks"]}},
{"id":"gap","step":"features.gapfill@1","in":{"table":"ali.table","index":["idx.index"]},"params":{"floor":3000}}]}"#;

/// A folder with the RT series in `data/` and `plan.json`, and the `rt_ref` text of its internal reference; `None` without python3 and numpy.
fn rt_series(tag: &str) -> Option<(PathBuf, String)> {
    let dir = std::env::temp_dir().join(format!(
        "mzlab_cli_rtref_slabs_{tag}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let tools = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools");
    let ok = Command::new("python3")
        .arg(tools.join("lr_synthetic.py"))
        .arg(dir.join("data"))
        .arg("--rt-series")
        .output()
        .is_ok_and(|o| o.status.success());
    if !ok {
        // CI must run this test, never skip it
        assert!(
            ["MZLAB_GOLDEN_STRICT", "CI", "GITHUB_ACTIONS"]
                .iter()
                .all(|k| std::env::var_os(k).is_none()),
            "python3 or numpy missing"
        );
        eprintln!("skipped: python3/numpy not available");
        return None;
    }
    std::fs::write(dir.join("plan.json"), PLAN).unwrap();
    let r =
        mzlab_core::json::parse(&std::fs::read(dir.join("data/rts-ref.json")).unwrap()).unwrap();
    let num = |k: &str| r.get(k).and_then(|v| v.f64()).unwrap();
    Some((dir, format!("{}@{}:0.3", num("mz"), num("rt"))))
}

/// `flow run` of the chain in `dir` with `extra` arguments; the table and the gap-filled one are removed first, so only the alignment runs again.
fn run(dir: &Path, extra: &[&str]) -> Vec<(String, Vec<u8>)> {
    let out = dir.join("out");
    for name in ["ali.mzfeat", "gap.mzfeat"] {
        let _ = std::fs::remove_file(out.join(name));
    }
    let (plan, data) = (dir.join("plan.json"), dir.join("data"));
    let mut args = vec![p(&plan), "--in", p(&data), "--out", p(&out)];
    args.extend(extra);
    let o = flow_run(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    folder(&out)
}

fn file<'a>(run: &'a [(String, Vec<u8>)], name: &str) -> &'a [u8] {
    &run.iter().find(|(n, _)| n == name).unwrap().1
}

fn text<'a>(run: &'a [(String, Vec<u8>)], name: &str) -> &'a str {
    std::str::from_utf8(file(run, name)).unwrap()
}

#[test]
fn the_slabs_apply_the_rt_reference_and_write_the_table_of_the_alignment_in_memory() {
    let Some((dir, spec)) = rt_series("on") else {
        return;
    };
    for mode in ["ion", "family"] {
        let (m, r) = (format!("ali.mode={mode}"), format!("ali.rt_ref={spec}"));
        let memory = run(&dir, &["--set", &m, "--set", &r]);
        let slabs = run(&dir, &["--set", &m, "--set", &r, "--budget-mb", "0.01"]);
        assert!(
            text(&memory, "prov.json").contains("\"via\":\"memory\""),
            "{mode}"
        );
        assert!(
            text(&slabs, "prov.json").contains("\"via\":\"slabs\""),
            "{mode}: {}",
            text(&slabs, "prov.json")
        );
        for name in ["ali.mzfeat", "gap.mzfeat"] {
            assert!(file(&memory, name) == file(&slabs, name), "{mode} {name}");
        }
        let report = text(&slabs, "report.json");
        assert!(report.contains("\"rt_ref\""), "{mode}: {report}");
        assert!(
            !report.contains("shifts are reported, not applied"),
            "{report}"
        );
        // the reference moves the rows in slabs too: the table without it is another one
        let plain = run(&dir, &["--set", &m, "--budget-mb", "0.01"]);
        assert!(
            file(&plain, "ali.mzfeat") != file(&slabs, "ali.mzfeat"),
            "{mode}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
