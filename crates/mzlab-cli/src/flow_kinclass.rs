//! The native executor of `table.kinetic_class@1`: the class of each feature of a `.mzfeat` in each condition (`mzlab_feat::flow_kinetic_class`), written as
//! `kinetic-class/1`. The samples file is optional (roles, times and series; without it the roles and times come from the file names). Called by `flow.rs`.

use crate::flow::{read_one, write_made, Exec, FileRunner};
use mzlab_core::error::Result;
use mzlab_core::flow::{Artifact, Job};
use mzlab_core::step::DataType;

/// The step of this file, chained into the list of `flow.rs`.
pub(crate) const EXECUTORS: &[(&str, Exec)] = &[("table.kinetic_class", Exec::File("report", kinetic_class_job))];

fn kinetic_class_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    let wired = job.inputs.iter().any(|(p, v)| p == "samples" && !v.is_empty());
    let samples = if wired { Some(read_one(r, job, "samples")?) } else { None };
    let text = mzlab_feat::flow_kinetic_class::kinetic_class_text(&job.resolved.params, &table.0, &table.1, samples.as_ref().map(|s| s.1.as_slice()))?;
    write_made(r, job, text, DataType::Report)
}
