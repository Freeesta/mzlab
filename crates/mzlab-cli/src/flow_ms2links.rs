//! The native executor of `features.ms2_link@1`: the MS2 of the `.mzidx` of DDA and dedicated MS2 files linked to the rows of a table, with the manual
//! decisions of the optional `decisions` port. The text is `mzlab_feat::ms2links::link_text`, shared with the browser; this file only reads and writes
//! the files. Declared in `flow_drift.rs` and chained there, so that `lib.rs` and `flow.rs` do not grow.

use crate::flow::{all_inputs, read_one, write_made, FileRunner};
use mzlab_core::error::{Error, Result};
use mzlab_core::flow::{Artifact, Job};
use mzlab_core::idxread::ReadAt;
use mzlab_core::json::Value;
use mzlab_core::step::DataType;
use mzlab_feat::ms2links::link_text;

pub(crate) fn job(r: &FileRunner, job: &Job) -> Result<Artifact> {
    let table = read_one(r, job, "table")?;
    let wired = |port: &str| job.inputs.iter().any(|(n, v)| n == port && !v.is_empty());
    let decisions = if wired("decisions") {
        Some(read_one(r, job, "decisions")?.1)
    } else {
        None
    };
    let arts = job
        .inputs
        .iter()
        .find(|(n, _)| n == "index")
        .map(|(_, v)| v.as_slice())
        .unwrap_or_default();
    let names: Vec<String> = arts.iter().map(|a| r.source_name(a)).collect();
    let paths = all_inputs(r, job, "index");
    let mut open = |k: usize| -> Result<(Box<dyn ReadAt>, u64)> {
        let p = paths
            .get(k)
            .ok_or_else(|| Error::new("err.flow.port.missing").with("port", "index"))?;
        let f = std::fs::File::open(p)
            .map_err(|e| Error::new("error.io").with("detail", e.to_string()))?;
        let size = f
            .metadata()
            .map_err(|e| Error::new("error.io").with("detail", e.to_string()))?
            .len();
        Ok((Box::new(f), size))
    };
    let params = Value::Obj(job.resolved.params.clone());
    let text = link_text(&names, &mut open, &table.1, decisions.as_deref(), &params)?;
    write_made(r, job, text, DataType::Report)
}

#[cfg(test)]
#[path = "flow_ms2links_tests.rs"]
mod tests;
