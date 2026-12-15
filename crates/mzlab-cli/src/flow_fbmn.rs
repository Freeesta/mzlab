//! The native executor of `export.fbmn_bundle@1`: the file wrapper of `mzlab_feat::flow_fbmn` (the one implementation the browser runs too). It reads the table, the MGF of
//! `spectra.ms2` and, when wired, the `ionnet/1` of `features.group`, and writes the three files GNPS takes. Called by `flow.rs`.

use crate::flow::{read_one, Exec, FileRunner};
use crate::flow_made::Made;
use mzlab_core::error::Result;
use mzlab_core::flow::Job;
use mzlab_core::step::DataType;

pub(crate) const EXECUTORS: &[(&str, Exec)] = &[("export.fbmn_bundle", Exec::Made(fbmn_job))];

fn fbmn_job(r: &FileRunner, job: &Job) -> Result<Made> {
    let table = read_one(r, job, "table")?;
    let spectra = read_one(r, job, "spectra")?;
    let groups = if job
        .inputs
        .iter()
        .any(|(p, v)| p == "groups" && !v.is_empty())
    {
        Some(read_one(r, job, "groups")?)
    } else {
        None
    };
    let m = mzlab_feat::flow_fbmn::bundle(
        &table.1,
        &spectra.1,
        groups.as_ref().map(|g| g.1.as_slice()),
    )?;
    let put = |name: String, text: String, ty: DataType| -> Result<_> {
        let out = r.work.join(name);
        crate::flow_out::lock::put(&out, text)?;
        r.keep(out, ty)
    };
    let id = &job.instance.id;
    let mut made = Made::new(
        "quant",
        put(format!("{id}.fbmn.quant.csv"), m.quant, DataType::Report)?,
    );
    made.extra = Some((
        "mgf",
        put(format!("{id}.fbmn.mgf"), m.mgf, DataType::Spectra)?,
    ));
    made.more = vec![(
        "pairs",
        put(format!("{id}.fbmn.pairs.csv"), m.pairs, DataType::Report)?,
    )];
    made.warnings = m.warnings.into_iter().map(String::from).collect();
    Ok(made)
}

#[cfg(test)]
#[path = "flow_fbmn_tests.rs"]
mod tests;
