//! `feature-uv-query`: what the table says about one row for the UV-Vis slot (`mzlab_core::uvfeat`): its id, retention time and the `(id, m/z, rt)` of every row. The DAD
//! side (the matrices, the delay) is not in the table, so the UV peak window and the co-eluting rows are decided there, not here.

use mzlab_core::error::Result;
use mzlab_core::json::Out;

use crate::aligned::Aligned;
use crate::row::check;
use crate::samples::Sample;

/// `{"id","mz","rt","others":[[id,mz,rt],...]}` of the row with `id` (`error.rowNotFound` when the table has none).
pub fn uv_query(t: &Aligned, s: &[Sample], id: u32) -> Result<String> {
    let r = check(t, s, id)?;
    let mut o = Out::default();
    o.raw("{\"id\":")
        .int(i64::from(id))
        .raw(",\"mz\":")
        .num(t.mz[r])
        .raw(",\"rt\":")
        .num(t.rt[r])
        .raw(",\"others\":[");
    for i in 0..t.len() {
        o.raw(if i > 0 { ",[" } else { "[" })
            .int(i as i64 + 1)
            .raw(",")
            .num(t.mz[i])
            .raw(",")
            .num(t.rt[i])
            .raw("]");
    }
    o.raw("]}");
    Ok(o.0)
}
