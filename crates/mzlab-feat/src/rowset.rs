//! `row_traces_set/1`: the `row_traces/2` of many rows in one file, beside the table, for a viewer that holds no `.mzidx` (the phone). One header line
//! `{schema, table_sha256, ppm, rows, ids}`, then one `row_traces/2` per line in the order of `ids`; each `.mzidx` is opened once.
use crate::aligned::Aligned;
use crate::norm::measured;
use crate::row::{apex_ms1, check, open_all, traces_in, Look};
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

/// The spectra of an isotope batch (`ion fit`, `iso-fit-batch/1`) over the rows `ids` (empty = every row): `{"spectra":[{"label","mz","y"},..]}`, one MS1 at the
/// apex of the row in each file with a peak (the spectrum `traces` shows, from 1 below to 4 above the m/z of the row), labelled `row id · file`, rows in the
/// order asked and files in the order of the series. With the members of the comparison added it is the request of `ion fit`.
pub fn iso_spectra<R: ReadAt>(
    t: &Aligned,
    s: &[Sample],
    ids: &[u32],
    mut open: impl FnMut(usize) -> Result<Index<R>>,
    look: Look,
) -> Result<String> {
    let all: Vec<u32> = (1..=t.len() as u32).collect();
    let ids = if ids.is_empty() { &all[..] } else { ids };
    let rows = ids
        .iter()
        .map(|&id| check(t, s, id))
        .collect::<Result<Vec<usize>>>()?;
    let mut idx = open_all(s, &mut open)?;
    let mut o = Out::default();
    o.raw("{\"spectra\":[");
    let mut n = 0;
    for (&id, &r) in ids.iter().zip(&rows) {
        for (k, smp) in s.iter().enumerate() {
            if measured(t, r, k).is_none() {
                continue;
            }
            let Some((_, mz, y)) = apex_ms1(t, r, k, &mut idx[k], look)? else {
                continue;
            };
            o.raw(if n > 0 { ",{\"label\":" } else { "{\"label\":" })
                .str(&format!("{id} \u{b7} {}", smp.file))
                .raw(",\"mz\":");
            o.floats(&mz);
            o.raw(",\"y\":");
            o.floats(&y);
            o.raw("}");
            n += 1;
        }
    }
    o.raw("]}\n");
    Ok(o.0)
}

pub const PLAN_SCHEMA: &str = "row_traces_plan/1";
/// Bytes of one XIC point at most: two numbers in their shortest form (≤ 23 characters) and their commas.
pub const POINT_BYTES: u64 = 48;
/// Bytes counted for the two spectra of a row (MS1 at the apex, MS2): a guess, since a spectrum has no cap of points.
pub const SPECTRA_BYTES: u64 = 16_384;

/// The `.mzidx` of one file for the plan: its path as the CLI would open it and its size, `None` when it is not there.
pub struct IndexAt {
    pub path: String,
    pub bytes: Option<u64>,
}

/// `row_traces_plan/1`, what `traces_set` would write, from the table alone (no `.mzidx` is read): the ids, the index of every file (missing ones listed) and
/// `est_bytes`, the XIC at its cap of points in every file plus `SPECTRA_BYTES` per row, so a large set is usually smaller than this.
pub fn plan(
    t: &Aligned,
    s: &[Sample],
    ids: &[u32],
    table_sha256: &str,
    files: &[IndexAt],
    look: Look,
) -> Result<String> {
    let all: Vec<u32> = (1..=t.len() as u32).collect();
    let ids = if ids.is_empty() { &all[..] } else { ids };
    for &id in ids {
        check(t, s, id)?;
    }
    let per_row: u64 = 200
        + SPECTRA_BYTES
        + s.iter()
            .map(|x| 40 + x.file.len() as u64 + crate::row::MAX_POINTS as u64 * POINT_BYTES)
            .sum::<u64>();
    let est = 120 + 11 * ids.len() as u64 + per_row * ids.len() as u64;
    let mut o = Out::default();
    o.raw("{\"schema\":")
        .str(PLAN_SCHEMA)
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
    o.raw("],\"indexes\":[");
    for (k, (f, smp)) in files.iter().zip(s).enumerate() {
        o.raw(if k > 0 { "," } else { "" })
            .raw("{\"file\":")
            .str(&smp.file)
            .raw(",\"index\":")
            .str(&f.path)
            .raw(",\"bytes\":");
        match f.bytes {
            Some(b) => o.int(b as i64),
            None => o.raw("null"),
        };
        o.raw("}");
    }
    o.raw("],\"missing\":[");
    for (k, f) in files.iter().filter(|f| f.bytes.is_none()).enumerate() {
        o.raw(if k > 0 { "," } else { "" }).str(&f.path);
    }
    o.raw("],\"est_bytes\":").int(est as i64).raw("}\n");
    Ok(o.0)
}
