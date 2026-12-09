//! `mz-match/1` export: the numeric match of the search box (`mzlab_core::search`); an error is JSON with a key.

use crate::error_json;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn search_number(req: &str) -> Result<String, JsValue> {
    mzlab_core::search::match_number(req).map_err(|e| error_json(&e))
}

/// `read/1`: every valid reading of a typed text (`mzlab_core::textread`), ranked; a text with none is still an answer with its `error`.
#[wasm_bindgen]
pub fn read_text(req: &str) -> Result<String, JsValue> {
    mzlab_core::textread::route(req).map_err(|e| error_json(&e))
}

/// `reflist/1`: a CSV of reference ions (`mzlab_core::reflist`) as items and line-numbered errors.
#[wasm_bindgen]
pub fn reflist_parse(req: &str) -> Result<String, JsValue> {
    mzlab_core::reflist::route(req).map_err(|e| error_json(&e))
}

/// `reflist-match/1`: the entries of a set of reference ions inside a window of an m/z (`mzlab_core::reflist::lookup`).
#[wasm_bindgen]
pub fn reflist_match(req: &str) -> Result<String, JsValue> {
    mzlab_core::reflist::lookup::route(req).map_err(|e| error_json(&e))
}
