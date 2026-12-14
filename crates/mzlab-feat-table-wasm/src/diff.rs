//! `table_diff`: what changed between two `.mzfeat` of the same files (`tablediff/1` or its CSV), the engine of `mzlab-cli table diff` and of the
//! app route `feat/table (kind=diff)` (`mzlab_feat::tablediff::table_diff`). Both tables are read by offsets, as the other exports read one.

use js_sys::Function;
use wasm_bindgen::prelude::*;

use crate::{js_err, table_reader};

/// `tablediff/1` (`csv` false) or its CSV of tables `a` and `b`; `params_json` and `samples_json` may be empty. Files that differ are
/// `err.tablediff.files` unless `allow_other_files`.
#[wasm_bindgen]
pub fn table_diff(
    read_a: Function,
    size_a: f64,
    read_b: Function,
    size_b: f64,
    params_json: &str,
    samples_json: &str,
    csv: bool,
) -> std::result::Result<String, JsValue> {
    mzlab_feat::tablediff::table_diff(
        (&mut table_reader(read_a), size_a as u64),
        (&mut table_reader(read_b), size_b as u64),
        params_json,
        samples_json.as_bytes(),
        csv,
    )
    .map_err(js_err)
}
