//! The reading half of the block `interp` of a `.mzfeat` (`interp/1`, written by `interp::store`): the meta key and the text of one row. Outside the feature
//! `interp` so that a step that only reads the block (`tp.pillars`, `.wasm` `flowkinclass`) does not carry the interpretation engine.

use mzlab_core::error::Result;
use mzlab_core::idxread::ReadAt;
use mzlab_core::json::Value;

use crate::store::bad;
use crate::store_read::open;

/// The meta key `interp` of a `.mzfeat` and the ids of the interpreted rows; `None` for a file without the block.
pub fn read_meta<R: ReadAt>(r: &mut R, size: u64) -> Result<Option<(Value, Vec<u32>)>> {
    let o = open(r, size, "table")?;
    let Some(m) = o.meta.get("interp").cloned() else {
        return Ok(None);
    };
    let ids = o.col(r, size, "interp_id", "u32", None, u32::from_le_bytes)?;
    Ok(Some((m, ids)))
}

/// The JSON of the row with id `id`, `None` when the row was not interpreted or the file has no block.
pub fn read_row<R: ReadAt>(r: &mut R, size: u64, id: u32) -> Result<Option<String>> {
    let Some((_, ids)) = read_meta(r, size)? else {
        return Ok(None);
    };
    let Ok(k) = ids.binary_search(&id) else {
        return Ok(None);
    };
    let o = open(r, size, "table")?;
    let off = o.col(
        r,
        size,
        "interp_off",
        "u32",
        Some((k, k + 2)),
        u32::from_le_bytes,
    )?;
    let (a, b) = (off[0] as usize, off[1] as usize);
    let bytes = o.col(r, size, "interp", "u8", Some((a, b)), |x: [u8; 1]| x[0])?;
    String::from_utf8(bytes).map(Some).map_err(|_| bad())
}
