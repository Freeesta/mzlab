//! `row_traces_set/1`: the `row_traces/2` of many rows in one file, beside the table, for a viewer that holds no `.mzidx` (the phone). One header line
//! `{schema, table_sha256, ppm, rows, ids}`, then one `row_traces/2` per line in the order of `ids`; each `.mzidx` is opened once.
use crate::aligned::Aligned;
use crate::row::{check, open_all, traces_in, Look};
use crate::samples::Sample;
use mzlab_core::error::Result;
use mzlab_core::idxread::{Index, ReadAt};
use mzlab_core::json::Out;

pub const SET_SCHEMA: &str = "row_traces_set/1";

/// `row_traces_set/1`, the file a phone reads beside its table: one header line `{schema, table_sha256, ppm, rows, ids}` and then the `row_traces/2` of each id, one per
/// line, in the order asked (`ids` empty = every row of the table). Every `.mzidx` is opened once. `table_sha256` ties the file to the table it was made from.
pub fn traces_set<R: ReadAt>(
    t: &Aligned,
    s: &[Sample],
    ids: &[u32],
    table_sha256: &str,
    mut open: impl FnMut(usize) -> Result<Index<R>>,
    look: Look,
) -> Result<String> {
    let all: Vec<u32>;
    let ids = if ids.is_empty() {
        all = (1..=t.len() as u32).collect();
        &all[..]
    } else {
        ids
    };
    for &id in ids {
        check(t, s, id)?;
    }
    let mut idx = open_all(s, &mut open)?;
    let mut o = Out::default();
    o.raw("{\"schema\":")
        .str(SET_SCHEMA)
        .raw(",\"table_sha256\":")
        .str(table_sha256)
        .raw(",\"ppm\":")
        .num(look.tol)
        .raw(",\"rows\":")
        .int(ids.len() as i64)
        .raw(",\"ids\":[");
    for (i, id) in ids.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).int(i64::from(*id));
    }
    o.raw("]}\n");
    for &id in ids {
        o.raw(&traces_in(t, s, id, &mut idx, look)?).raw("\n");
    }
    Ok(o.0)
}
