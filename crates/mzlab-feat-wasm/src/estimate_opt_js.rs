//! JS exports of «Try variants» (`estimate --optimize` of the CLI) for the map's feature table panel: the plan of the trials, the components of one
//! trial's aligned table and the `estimate-opt/1` answer. The plain functions are `mzlab_feat::estimate_opt`; the page runs each trial as a Flow plan.

use mzlab_core::json;
use wasm_bindgen::prelude::*;

/// A JSON array of strings (`["a.mzML", ...]`).
fn strings(text: &str) -> std::result::Result<Vec<String>, JsValue> {
    let v = json::parse(text.as_bytes()).map_err(crate::js_err)?;
    Ok(v.arr()
        .iter()
        .map(|s| s.str().unwrap_or("").to_string())
        .collect())
}

/// `estimate-opt-plan/1` of the files `names` (JSON array, the order of the page): the subset of `n` files and, when `estimate` (the aggregate
/// `estimate/1` of those files) is not empty, the trials around its values.
#[wasm_bindgen]
pub fn estimate_opt_plan(
    names: &str,
    n: f64,
    estimate: &str,
) -> std::result::Result<String, JsValue> {
    let names = strings(names)?;
    let e = (!estimate.is_empty()).then_some(estimate);
    mzlab_feat::estimate_opt::plan_text(&names, n as usize, e).map_err(crate::js_err)
}

/// The components of one trial's aligned table (`.mzfeat` bytes); `roles` the JSON array of the roles of its files in order.
#[wasm_bindgen]
pub fn estimate_opt_parts(table: &[u8], roles: &str) -> std::result::Result<String, JsValue> {
    mzlab_feat::estimate_opt::parts_text(table, &strings(roles)?).map_err(crate::js_err)
}

/// `estimate-opt/1` of the plan and the parts of the trials done (JSON array of `estimate_opt_parts` texts), the weights (`rows=2,...`) and whether it stopped.
#[wasm_bindgen]
pub fn estimate_opt_render(
    plan: &str,
    parts: &str,
    weights: &str,
    stopped: bool,
) -> std::result::Result<String, JsValue> {
    mzlab_feat::estimate_opt::render_text(plan, parts, weights, stopped).map_err(crate::js_err)
}
