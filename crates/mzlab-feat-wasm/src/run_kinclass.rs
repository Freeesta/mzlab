//! `table.kinetic_class` and `tp.pillars` in the browser (`.wasm` `flowkinclass`): the `kinetic-class/1` text of `mzlab_feat::flow_kinetic_class` and the `pillars/1` text of `mzlab_feat::flow_pillars`, the functions `flow run` calls.
//! A module of its own: the shape fits and the bootstrap took `flowcompare` +21 % (225,237 to 273,535 B), over the growth rule; loaded only when the step runs.

use mzlab_feat::flow_ms2::json_params;
use wasm_bindgen::prelude::*;

/// The `kinetic-class/1` text of `table.kinetic_class` on `table` (the bytes of a `.mzfeat`, named `name`) with an optional `samples/1` document (empty = none). Errors are JSON `{"error_key","params"}` texts.
#[wasm_bindgen]
pub fn flow_kinetic_class(
    params_json: &str,
    name: &str,
    table: &[u8],
    samples: &[u8],
) -> std::result::Result<String, JsValue> {
    let params = json_params(params_json).map_err(crate::js_err)?;
    let samples = (!samples.is_empty()).then_some(samples);
    mzlab_feat::flow_kinetic_class::kinetic_class_text(&params, name, table, samples)
        .map_err(crate::js_err)
}

/// The kinetic block of `table.kinetic_class` (`columns` on) as bytes (`KinBlock::to_bytes`); `flow_table_with_kin` of `flowtab` writes the table from it. Same arguments as `flow_kinetic_class`.
#[wasm_bindgen]
pub fn flow_kinetic_block(
    params_json: &str,
    name: &str,
    table: &[u8],
    samples: &[u8],
) -> std::result::Result<Vec<u8>, JsValue> {
    let params = json_params(params_json).map_err(crate::js_err)?;
    let samples = (!samples.is_empty()).then_some(samples);
    mzlab_feat::flow_kinetic_cols::kinetic_class_block(&params, name, table, samples)
        .map(|k| k.to_bytes())
        .map_err(crate::js_err)
}

/// The `pillars/1` text of `tp.pillars` on `tp` (the bytes of the `.mzfeat` of a `tp.link`, named `name`) with an optional `samples/1` document (empty = none) and the
/// transformation table `rules` (`regole_tp/3`, the file the page holds). Here because the kinetic pillar reuses the cells of `table.kinetic_class`.
#[wasm_bindgen]
pub fn flow_tp_pillars(
    params_json: &str,
    name: &str,
    tp: &[u8],
    samples: &[u8],
    rules: &[u8],
) -> std::result::Result<String, JsValue> {
    let params = json_params(params_json).map_err(crate::js_err)?;
    let samples = (!samples.is_empty()).then_some(samples);
    mzlab_feat::flow_pillars::pillars_text(&params, name, tp, samples, rules).map_err(crate::js_err)
}
