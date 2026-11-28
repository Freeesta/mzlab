//! The native executors of `table.compare@1` and `table.kinetic_class@1`: every feature of a `.mzfeat` against the reference and blank columns (`mzlab_core::statcmp`), written as `compare/1`.
//! The samples file is optional (it gives roles and times; without it the times come from the file names). The text is the one `table compare` prints and the
//! browser writes (`mzlab_feat::flow_compare`); the class of each feature per condition is `mzlab_feat::flow_kinetic_class` (`kinetic-class/1`). Called by `flow.rs`.

use crate::flow::{read_one, write_made, Exec, FileRunner};
use mzlab_core::error::Result;
use mzlab_core::flow::{Artifact, Job};
use mzlab_core::step::DataType;

/// The steps of this file, chained into the list of `flow.rs`.
pub(crate) const EXECUTORS: &[(&str, Exec)] = &[
    ("table.compare", Exec::File("report", compare_job)),
    (
        "table.kinetic_class",
        Exec::File("report", kinetic_class_job),
    ),
];

fn compare_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    run_text(r, job, mzlab_feat::flow_compare::compare_text)
}

fn kinetic_class_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    run_text(r, job, mzlab_feat::flow_kinetic_class::kinetic_class_text)
}

type TextFn =
    fn(&[(String, mzlab_core::json::Value)], &str, &[u8], Option<&[u8]>) -> Result<String>;

fn run_text(r: &FileRunner, job: &Job, engine: TextFn) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    let wired = job
        .inputs
        .iter()
        .any(|(p, v)| p == "samples" && !v.is_empty());
    let samples = if wired {
        Some(read_one(r, job, "samples")?)
    } else {
        None
    };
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
