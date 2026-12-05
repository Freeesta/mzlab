//! `features.ms2_link` in the browser: `mzlab_feat::ms2links::link_text`, the function `flow run` calls, over the `.mzidx` of the files as
//! `read(k, offset, length)`, and `decide_text` for a manual link or unlink (`spectrum link` of the CLI). Same `ms2links/1` bytes as the app.

use js_sys::Function;
use mzlab_core::error::Error;
use mzlab_core::idxread::ReadAt;
use mzlab_core::json::parse;
use wasm_bindgen::prelude::*;

use crate::{js_err, JsReader};

/// The `ms2links/1` text. `names_json`: the file names in the order of the indexes; `index_read(k, offset, length)` serves index `k` of
/// `index_sizes[k]` bytes; `table` is the `.mzfeat`; `decisions` the text of the decisions port (empty for none); `params_json` the resolved parameters.
#[wasm_bindgen]
pub fn ms2_link(
    index_read: Function,
    index_sizes: Vec<f64>,
    names_json: &str,
    table: &[u8],
    decisions: &[u8],
    params_json: &str,
) -> Result<String, JsValue> {
    let params = parse(params_json.as_bytes()).map_err(js_err)?;
    let list = parse(names_json.as_bytes()).map_err(js_err)?;
    let names: Vec<String> = list
        .arr()
        .iter()
        .map(|n| n.str().unwrap_or("").to_string())
        .collect();
    let mut open = |k: usize| -> mzlab_core::error::Result<(Box<dyn ReadAt>, u64)> {
        let size = *index_sizes
            .get(k)
            .ok_or_else(|| Error::new("err.flow.port.missing").with("port", "index"))?;
        Ok((
            Box::new(JsReader {
                read: index_read.clone(),
                k: k as u32,
            }),
            size as u64,
        ))
    };
    let decisions = (!decisions.is_empty()).then_some(decisions);
    mzlab_feat::ms2links::link_text(&names, &mut open, table, decisions, &params).map_err(js_err)
}

/// The decisions file after one more decision (`before` empty for none): the text `spectrum link` writes.
#[wasm_bindgen]
pub fn ms2_decide(before: &[u8], decision: &str) -> Result<String, JsValue> {
    mzlab_feat::ms2links::decide_text(before, decision.as_bytes()).map_err(js_err)
}
