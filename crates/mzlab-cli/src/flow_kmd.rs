//! The native executors of `table.kmd@1` (the Kendrick mass defect and the candidate series of a repeating unit, `stat::kmd_json`) and, at the end, of
//! `table.halogen@1`. Only the m/z and the RT of the rows are read; the text is shared with the browser. Called by `flow.rs`.

use crate::flow::{read_one, write_made, Exec, FileRunner};
use mzlab_core::error::Result;
use mzlab_core::flow::{Artifact, Job};
use mzlab_core::step::DataType;

/// The two steps of this file, chained by `flow::all_executors`.
pub(crate) const EXECUTORS: &[(&str, Exec)] = &[
    ("table.kmd", Exec::File("report", kmd_job)),
    ("table.halogen", Exec::File("report", halogen_job)),
];

/// The `kmd` text of the rows of `table` under the parameters of the job (`mzlab_feat::flow_stat::kmd_text`, shared with the browser).
pub fn kmd_text(job: &Job, table: &[u8]) -> Result<String> {
    mzlab_feat::flow_stat::kmd_text(&job.resolved.params, table)
}

pub(crate) fn kmd_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    write_made(r, job, kmd_text(job, &table.1)?, DataType::Report)
}

/// `table.halogen@1`: the `halogen/1` text of the table (`mzlab_feat::halogen::halogen_text`, shared with the browser).
pub(crate) fn halogen_job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    write_made(
        r,
        job,
        mzlab_feat::halogen::halogen_text(&job.resolved.params, &table.1)?,
        DataType::Report,
    )
}

#[cfg(test)]
#[path = "flow_halogen_tests.rs"]
mod halogen_tests;
