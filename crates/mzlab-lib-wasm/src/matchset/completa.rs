//! `complete_index`: the export that gives a slim `.mzlib` (the site's download, without its Flash index) the two index sections; see `mzlab_lib::build::complete_index`.
use crate::{js_err, scratch, JsIo};
use js_sys::Function;
use mzlab_lib::read::{cache_budget, Library};
use serde_json::json;
use wasm_bindgen::prelude::*;

/// Adds the Flash index to a slim `.mzlib` of `size` bytes (`mzlab_lib::build::complete_index`): `read`/`write` are the same file (an OPFS handle or memory), the
/// scratch pair a temporary one. Answers `{"bytes", "added"}`; `added` is false when the file already had its index.
#[wasm_bindgen]
pub fn complete_index(
    size: f64,
    read: Function,
    write: Function,
    scratch_read: Function,
    scratch_write: Function,
) -> std::result::Result<String, JsValue> {
    let src = JsIo {
        read: Some(read),
        write: None,
        len: size as u64,
    };
    let lib = Library::open(src, cache_budget(true)).map_err(js_err)?;
    let mut sc = scratch(scratch_read, scratch_write);
    sc.len = 0;
    let mut out = JsIo {
        read: None,
        write: Some(write),
        len: size as u64,
    };
    let c = mzlab_lib::build::complete_index(&lib, &mut out, sc).map_err(js_err)?;
    Ok(json!({"bytes": c.bytes, "added": c.added}).to_string())
}
