//! The opt-in table output of `table.kinetic_class@1` (`columns` = `on`): the same `.mzfeat` with the class and the numbers of every condition as columns
//! (`kin_block`), so the table view can sort and filter by class. Same rows, same order, nothing removed; an absent number is NaN, never 0.
//! Bytes in, bytes out, so `flow run` and the browser module `flowkinclass` write the same bytes.

use crate::flow_kinetic_class::{classify, Classified};
use crate::kin_block::{KinBlock, KIN_CLASSES};
use crate::store::{origin_from_meta, read_evid, read_table, write_table_kin};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::Value;

/// Is `columns` on in `params`? Off (the default) writes no table; anything but `off` and `on` is refused.
pub fn columns_on(params: &[(String, Value)]) -> Result<bool> {
    match params
        .iter()
        .find(|(k, _)| k == "columns")
        .and_then(|(_, v)| v.str())
    {
        None | Some("off") => Ok(false),
        Some("on") => Ok(true),
        Some(_) => Err(Error::new("err.compare.param").with("detail", "columns must be off or on")),
    }
}

/// The `.mzfeat` `table` with the kinetic columns of `table.kinetic_class` under `params`; `samples` is an optional `samples/1` document.
pub fn kinetic_class_table(
    params: &[(String, Value)],
    name: &str,
    table: &[u8],
    samples: Option<&[u8]>,
) -> Result<Vec<u8>> {
    if !table.starts_with(b"MZFEAT") {
        return Err(Error::new("err.compare.input").with(
            "detail",
            "the kinetic columns need a .mzfeat table, a CSV has no place for them",
        ));
    }
    let Classified { conds, cells, .. } = classify(params, name, table, samples)?;
    let nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
    let mut k = KinBlock {
        conditions: conds.iter().map(|c| c.name.clone()).collect(),
        ..KinBlock::default()
    };
    for c in cells.iter().flatten() {
        k.class
            .push(KIN_CLASSES.iter().position(|x| *x == c.class).unwrap_or(3) as u8);
        k.max_t0.push(nan(c.ratios[0]));
        k.max_blank.push(nan(c.ratios[1]));
        k.treated_dark.push(nan(c.ratios[2]));
        k.t_max.push(nan(c.t_max));
        k.t_half.push(nan(c.t_half.map(|h| h[0])));
    }
    let (t, meta) = read_table(table)?;
    let recipe = meta.get("recipe").and_then(Value::str).unwrap_or("");
    let evid = read_evid(table).unwrap_or_default();
    Ok(write_table_kin(
        &t,
        &k,
        recipe,
        &origin_from_meta(&meta),
        &evid,
    ))
}
