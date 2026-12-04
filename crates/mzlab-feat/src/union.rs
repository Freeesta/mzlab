//! `features.union`: the `.mzfeat` tables of several series written as the CSV of `mzlab-cli features` (`id, mz, rt, rt_range:min, rt_range:max`, the
//! same decimals as `export::csv_full`) and joined by `mzlab_core::series_union` into ONE target list for `quant.targets`, with the `union/1` document
//! of every merge, conflict, drop and automatic choice. The CLI executor and the `flowtab` `.wasm` both call `union_text`, so the bytes are the same.

use crate::export::fix;
use crate::store::{origin_from_meta, read_table};
use crate::table::{CELL_DETECTED, CELL_FILLED, CELL_TARGETED};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, Value};
use mzlab_core::series_union::{run, Params};

/// The target list (CSV) and the `union/1` document.
#[derive(Debug, Clone)]
pub struct Made {
    pub csv: String,
    pub doc: String,
}

/// The CSV of one series from its `.mzfeat`: the ids are the stable row ids of the table, the window is the median RT range of the row (empty without one).
pub fn series_csv(table: &[u8]) -> Result<String> {
    let (t, _) = read_table(table)?;
    let mut out = String::from("id,mz,rt,rt_range:min,rt_range:max\n");
    for r in 0..t.len() {
        let q = (!t.meta.is_empty()).then(|| t.meta.get(r));
        let edge = |v: Option<f32>| {
            v.filter(|x| x.is_finite())
                .map_or(String::new(), |x| fix(f64::from(x), 4))
        };
        out += &format!(
            "{},{},{},{},{}\n",
            t.id(r),
            fix(t.mz[r], 5),
            fix(t.rt[r], 4),
            edge(q.as_ref().map(|q| q.rt_lo)),
            edge(q.as_ref().map(|q| q.rt_hi)),
        );
    }
    Ok(out)
}

/// The same table as an aligned one (`states` given): one `datafile:<F>:feature_state` column per file so `series_union` makes a series of each file and
/// keeps the rows whose state is accepted; `F` is the input name without its extension, `fileN` for a table that names none.
pub fn aligned_csv(table: &[u8]) -> Result<String> {
    let (t, meta) = read_table(table)?;
    let names = origin_from_meta(&meta).inputs;
    let file = |k: usize| {
        names.get(k).map_or(format!("file{}", k + 1), |(n, _)| {
            n.rsplit_once('.').map_or(n.clone(), |(a, _)| a.to_string())
        })
    };
    let mut out = String::from("id,mz,rt,rt_range:min,rt_range:max");
    for k in 0..t.n_files {
        out += &format!(",datafile:{}:feature_state", file(k));
    }
    out.push('\n');
    let flat = series_csv(table)?;
    for (r, line) in flat.lines().skip(1).enumerate() {
        out += line;
        for k in 0..t.n_files {
            out += match t.state[r * t.n_files + k] {
                CELL_DETECTED => ",DETECTED",
                CELL_FILLED => ",FILLED",
                CELL_TARGETED => ",TARGETED",
                _ => ",UNKNOWN",
            };
        }
        out.push('\n');
    }
    Ok(out)
}

/// `tables`: `(name, .mzfeat bytes)` of each series in the order of the plan (the first fixes the RT frame); `params` the canonical parameters of the step.
pub fn union_text(params: &[(String, Value)], tables: &[(String, Vec<u8>)]) -> Result<Made> {
    let p = Params::from_json(Some(&Value::Obj(join_params(params))))?;
    // `states` asks for one series per file of each table; without it a table is one series, as it always was
    let by_file = p.states.is_some();
    let named = tables
        .iter()
        .map(|(n, b)| {
            Ok((
                n.clone(),
                if by_file {
                    aligned_csv(b)?
                } else {
                    series_csv(b)?
                },
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let doc = run(&named, &p)?;
    let csv = parse(doc.as_bytes())
        .ok()
        .and_then(|v| v.get("csv").and_then(Value::str).map(String::from))
        .ok_or_else(|| Error::new("err.union.request"))?;
    Ok(Made { csv, doc })
}

/// The parameters of the join alone: `blank_fold` and `blank_tol` belong to the contaminant columns added afterwards (`contaminant::flag_targets`).
pub fn join_params(params: &[(String, Value)]) -> Vec<(String, Value)> {
    params
        .iter()
        .filter(|(k, _)| !BLANK_PARAMS.contains(&k.as_str()))
        .cloned()
        .collect()
}

/// The parameters of the contaminant columns of the list.
pub const BLANK_PARAMS: [&str; 2] = ["blank_fold", "blank_tol"];
