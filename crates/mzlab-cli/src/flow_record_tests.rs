//! The record the browser writes: the reports of the jobs of the base chain (the files of a native run, the estimates and the memory of `job_meta`) give, through
//! the route `record_prov`/`record_run_report`, the `prov.json` and `report.json` of `flow run` byte for byte, apart from the times and the heap.

use crate::flow_run_tests::{fixture, flow_run, p, untimed};
use mzlab_core::budget::sha256_hex;
use mzlab_core::error::Result;
use mzlab_core::idxread::Index;
use mzlab_core::json::{Out, Value};
use mzlab_core::step::json::registry_json;
use mzlab_feat::slabs::Stored;
use mzlab_ops::run::feat::run::meta::{job_lineage_text, job_meta_series, meta_json};
use std::path::Path;

#[path = "flow_lobe_tests.rs"]
mod flow_lobe_tests;
#[path = "flow_warp_tests.rs"]
mod flow_warp_tests;

/// The stored files of a series held in memory.
pub(crate) struct Held(Vec<Vec<u8>>);

impl Stored for Held {
    fn count(&self) -> usize {
        self.0.len()
    }
    fn bytes(&mut self, k: usize) -> Result<Vec<u8>> {
        Ok(self.0[k].clone())
    }
}

fn open(out: &Path, name: &str) -> Index<std::fs::File> {
    let f = std::fs::File::open(out.join(name)).unwrap();
    let size = f.metadata().unwrap().len();
    Index::open(f, size).unwrap()
}

/// The report of a job as the page writes it: the file it made and, for a feature step, the meta.
pub(crate) fn report(
    out: &Path,
    (instance, item): (&str, Option<&str>),
    (port, file, ty): (&str, &str, &str),
    meta: Option<String>,
) -> String {
    let bytes = std::fs::read(out.join(file)).unwrap();
    let mut o = Out::default();
    o.raw("{\"instance\":").str(instance).raw(",\"item\":");
    match item {
        Some(n) => o.str(n),
        None => o.raw("null"),
    };
    o.raw(",\"outputs\":[{\"port\":")
        .str(port)
        .raw(",\"label\":")
        .str(file);
    o.raw(",\"type\":")
        .str(ty)
        .raw(",\"sha256\":")
        .str(&sha256_hex(&bytes));
    o.raw(",\"bytes\":")
        .int(bytes.len() as i64)
        .raw("}],\"ms\":1");
    if let Some(m) = meta {
        let v = mzlab_core::json::parse(m.as_bytes()).unwrap();
        // the meta says when the files of a detection are unit resolution (the preset `flow run` records): the page forwards it as it is
        if let Some(Value::Str(id)) = v.get("preset") {
            o.raw(",\"preset\":").str(id);
        }
        o.raw(",\"estimates\":")
            .raw(&mzlab_core::flow::value_text(v.get("estimates").unwrap()));
        o.raw(",\"mem\":")
            .raw(&mzlab_core::flow::value_text(v.get("mem").unwrap()));
        // what an alignment says of its series (`lobes_note`): the page spreads the whole meta into the report
        if let Some(f) = v.get("file") {
            o.raw(",\"file\":").raw(&mzlab_core::flow::value_text(f));
        }
    }
    o.raw("}").0.clone()
}

/// The meta of `instance` for the file `own` of the run in `out` (the first index of the series is the first file); `stored` is what an alignment reads.
fn meta_of(
    out: &Path,
    plan: &str,
    (instance, own): (&str, &str),
    stored: Option<&mut Held>,
) -> String {
    meta_for(out, plan, (instance, "idx-s_t000.mzidx", own), stored)
}

/// `meta_of` with the index of the first file of the series named.
pub(crate) fn meta_for(
    out: &Path,
    plan: &str,
    (instance, first, own): (&str, &str, &str),
    stored: Option<&mut Held>,
) -> String {
    let registry = registry_json(&crate::flow::steps());
    let reg = mzlab_core::step::registry_from_value(
        &mzlab_core::json::parse(registry.as_bytes()).unwrap(),
    )
    .unwrap();
    let (mut first, mut own) = (open(out, first), open(out, own));
    let budget = mzlab_core::budget_auto::native_auto_mb();
    let src = stored.map(|h| h as &mut dyn Stored);
    // the indexes of the whole series: each file is filled at the floor it measured on its own, and the record lists them
    let mut names: Vec<String> = std::fs::read_dir(out)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("idx-") && n.ends_with(".mzidx"))
        .collect();
    names.sort();
    meta_json(
        &job_meta_series(
            &job_lineage_text(plan.as_bytes(), &reg, instance).unwrap(),
            (&mut first, &mut own),
            (names.len(), |k| Ok(open(out, &names[k]))),
            src,
            budget,
        )
        .unwrap(),
    )
}

/// The reports of the steps by file of the chain (index, detection) and the detections the alignment reads.
fn per_file(out: &Path, plan: &str) -> (Vec<String>, Vec<Vec<u8>>) {
    let (mut jobs, mut peaks) = (Vec::new(), Vec::new());
    for r in ["s_t000", "s_t010", "s_t030"] {
        let item = format!("{r}.mzML");
        let idx = format!("idx-{r}.mzidx");
        jobs.push(report(
            out,
            ("idx", Some(&item)),
            ("index", &idx, "mzidx"),
            None,
        ));
        let det = format!("det-{r}.mzfeatf");
        let meta = meta_of(out, plan, ("det", &idx), None);
        jobs.push(report(
            out,
            ("det", Some(&item)),
            ("peaks", &det, "peaks"),
            Some(meta),
        ));
        peaks.push(std::fs::read(out.join(det)).unwrap());
    }
    (jobs, peaks)
}

/// The reports of the jobs of the chain, as the page writes them.
fn reports(out: &Path, plan: &str) -> Vec<String> {
    let (mut jobs, peaks) = per_file(out, plan);
    for (id, file) in [("ali", "ali.mzfeat"), ("gap", "gap.mzfeat")] {
        let meta = meta_of(
            out,
            plan,
            (id, "idx-s_t000.mzidx"),
            Some(&mut Held(peaks.clone())),
        );
        jobs.push(report(
            out,
            (id, None),
            ("table", file, "table"),
            Some(meta),
        ));
    }
    jobs
}

/// `modules` (the SHA-256 of the executable) and the `commit` of the CLI build script are the keys only the CLI writes: the page passes the hashes of its
/// own `.wasm`, which carries no commit.
fn without_modules(text: &str) -> String {
    let commit = text
        .find("\"commit\":\"")
        .map(|a| a..a + "\"commit\":\"".len() + 41 + 1);
    let text = &match commit {
        Some(r) => format!("{}{}", &text[..r.start], &text[r.end..]),
        None => text.to_string(),
    };
    // the citation is a CLI-side key of prov.json (the page's route writes the record without it), like the modules
    let text = &text.replacen(&format!("{},", crate::citation::member()), "", 1);
    let from = text.find(",\"modules\":{").unwrap();
    format!(
        "{}{}",
        &text[..from],
        &text[from + text[from..].find('}').unwrap() + 1..]
    )
}

/// The record the route gives of `jobs` is the `prov.json` and the `report.json` of `flow run` in `out`, apart from the times; gives the prov.
pub(crate) fn same_record(out: &Path, plan: &str, jobs: &[String]) -> String {
    let mut body = Out::default();
    body.raw("{\"plan\":")
        .str(plan)
        .raw(",\"registry\":")
        .raw(&registry_json(&crate::flow::steps()));
    body.raw(",\"jobs\":[").raw(&jobs.join(",")).raw("]}");
    let prov = mzlab_core::flow::sched_route("record_prov", &body.0).unwrap();
    let native = without_modules(&std::fs::read_to_string(out.join("prov.json")).unwrap());
    assert_eq!(untimed(&prov), untimed(&native));
    let mut c = Out::default();
    c.raw("{\"prov\":").str(&prov).raw(",\"outputs\":[]}");
    let run = mzlab_core::flow::sched_route("record_run_report", &c.0).unwrap();
    let native = without_modules(&std::fs::read_to_string(out.join("report.json")).unwrap());
    assert_eq!(untimed(&run), untimed(&native));
    prov
}

#[test]
fn the_reports_of_the_base_chain_give_the_prov_and_the_corsa_of_flow_run() {
    let (dir, _) = fixture("record");
    let out = dir.join("out");
    let o = flow_run(&[
        p(&dir.join("plan.json")),
        "--in",
        p(&dir.join("data")),
        "--out",
        p(&out),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let plan = std::fs::read_to_string(out.join("plan.json")).unwrap();
    let prov = same_record(&out, &plan, &reports(&out, &plan));
    assert!(matches!(
        mzlab_core::json::parse(prov.as_bytes()),
        Ok(Value::Obj(_))
    ));
}

#[test]
fn prov_names_the_executable_that_ran() {
    let (dir, _) = fixture("module");
    let out = dir.join("out");
    let o = flow_run(&[
        p(&dir.join("plan.json")),
        "--in",
        p(&dir.join("data")),
        "--out",
        p(&out),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let prov =
        mzlab_core::json::parse(std::fs::read(out.join("prov.json")).unwrap().as_slice()).unwrap();
    let exe = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let agent = prov.get("agent").unwrap();
    assert_eq!(
        agent
            .get("modules")
            .and_then(|m| m.get("mzlab-cli"))
            .and_then(|s| s.str()),
        Some(mzlab_core::budget::sha256_hex(&exe).as_str())
    );
    assert!(agent.get("target").is_some());
}

#[test]
fn a_run_with_a_failed_job_gives_its_record_with_the_error() {
    let (dir, _) = fixture("record_failed");
    // a negative file in a positive series: the alignment refuses it and the gap filling does not run
    for (k, n) in ["s_t000", "s_t010", "s_t030"].iter().enumerate() {
        let pol = if k == 1 { -1 } else { 1 };
        let text = crate::flow_bentazone_tests::mzml(k, pol, true);
        std::fs::write(dir.join("data").join(format!("{n}.mzML")), text).unwrap();
    }
    let out = dir.join("out");
    let o = flow_run(&[
        p(&dir.join("plan.json")),
        "--in",
        p(&dir.join("data")),
        "--out",
        p(&out),
    ]);
    assert_eq!(o.code, 1, "{}", o.stderr);
    let plan = std::fs::read_to_string(out.join("plan.json")).unwrap();
    // the page reports the failed job with the error and the parameters the scheduler names (`jobs`); the gap filling did not run
    let (mut jobs, _) = per_file(&out, &plan);
    jobs.push(
        r#"{"instance":"ali","item":null,"error_key":"err.flow.align.polarity","params":{"positive":"s_t000.mzML, s_t030.mzML","negative":"s_t010.mzML"}}"#.into(),
    );
    let prov = same_record(&out, &plan, &jobs);
    assert!(prov.contains("err.flow.align.polarity"), "{prov}");
}
