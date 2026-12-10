//! The native executors of `table.compare@1`, `table.kinetic_class@1`, `table.trend@1` (`trend/1`) and `tp.pillars@1` (`mzlab_feat::flow_pillars`, `pillars/1`): every feature of a `.mzfeat` against the reference and blank columns (`mzlab_core::statcmp`), written as `compare/1`.
//! The samples file is optional (it gives roles and times; without it the times come from the file names). The text is the one `table compare` prints and the
//! browser writes (`mzlab_feat::flow_compare`); the class of each feature per condition is `mzlab_feat::flow_kinetic_class` (`kinetic-class/1`). Called by `flow.rs`.

use crate::flow::{read_one, write_made, Exec, FileRunner};
use crate::flow_made::Made;
use mzlab_core::error::Result;
use mzlab_core::flow::{Artifact, Job};
use mzlab_core::step::DataType;

/// The steps of this file, chained into the list of `flow.rs`.
pub(crate) const EXECUTORS: &[(&str, Exec)] = &[
    ("table.compare", Exec::File("report", compare_job)),
    ("table.kinetic_class", Exec::Made(kinetic_class_job)),
    ("table.trend", Exec::File("report", trend_job)),
    ("tp.pillars", Exec::File("report", pillars_job)),
];

/// The transformation table whose RT directions the pillars read (the one `tp.link` and `tp.network` use).
const RULES: &[u8] = include_bytes!("../../../TP_Mine/data/regole_tp_3.json");

/// `tp.pillars`: `pillars/1` of the `.mzfeat` of a `tp.link` (port `tp`) with the optional samples file.
fn pillars_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    let tp = read_one(r, job, "tp")?;
    let samples = optional_samples(r, job)?;
    let text = mzlab_feat::flow_pillars::pillars_text(
        &job.resolved.params,
        &tp.0,
        &tp.1,
        samples.as_ref().map(|s| s.1.as_slice()),
        RULES,
    )?;
    write_made(r, job, text, DataType::Report)
}

fn compare_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    run_text(r, job, mzlab_feat::flow_compare::compare_text)
}

/// The report and, with `columns` on, the table with the class columns (`features`).
fn kinetic_class_job(r: &FileRunner, job: &Job) -> Result<Made> {
    let report = run_text(r, job, mzlab_feat::flow_kinetic_class::kinetic_class_text)?;
    let mut made = Made::new("report", report);
    if !mzlab_feat::flow_kinetic_cols::columns_on(&job.resolved.params)? {
        return Ok(made);
    }
    let table = read_one(r, job, "table")?;
    let samples = optional_samples(r, job)?;
    let bytes = mzlab_feat::flow_kinetic_cols::kinetic_class_table(
        &job.resolved.params,
        &table.0,
        &table.1,
        samples.as_ref().map(|s| s.1.as_slice()),
    )?;
    let out = r.work.join(format!("{}.features.mzfeat", job.instance.id));
    crate::flow_out::lock::put(&out, bytes)?;
    made.extra = Some(("features", r.keep(out, DataType::Table)?));
    Ok(made)
}

/// `table.trend`: `trend/1` of the table with the optional samples file and `annot/1` levels.
fn trend_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    let samples = optional_samples(r, job)?;
    let wired = job
        .inputs
        .iter()
        .any(|(p, v)| p == "levels" && !v.is_empty());
    let levels = wired.then(|| read_one(r, job, "levels")).transpose()?;
    let text = mzlab_feat::flow_trend::trend_text(
        &job.resolved.params,
        &table.0,
        &table.1,
        samples.as_ref().map(|s| s.1.as_slice()),
        levels.as_ref().map(|s| s.1.as_slice()),
    )?;
    write_made(r, job, text, DataType::Report)
}

fn optional_samples(r: &FileRunner, job: &Job) -> Result<Option<(String, Vec<u8>)>> {
    let wired = job
        .inputs
        .iter()
        .any(|(p, v)| p == "samples" && !v.is_empty());
    wired.then(|| read_one(r, job, "samples")).transpose()
}

type TextFn =
    fn(&[(String, mzlab_core::json::Value)], &str, &[u8], Option<&[u8]>) -> Result<String>;

fn run_text(r: &FileRunner, job: &Job, engine: TextFn) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    let samples = optional_samples(r, job)?;
    let text = engine(
        &job.resolved.params,
        &table.0,
        &table.1,
        samples.as_ref().map(|s| s.1.as_slice()),
    )?;
    write_made(r, job, text, DataType::Report)
}

#[cfg(test)]
#[path = "flow_kinclass_tests.rs"]
mod kinclass_tests;

#[cfg(test)]
#[path = "flow_pillars_tests.rs"]
mod pillars_tests;

#[cfg(test)]
#[path = "flow_trend_tests.rs"]
mod trend_tests;
