//! wasm-bindgen bridge of the formulas of MS2 peaks (`mzlab_core::composition::annot_route`, `ms2-annot/1`): the page sends one request object as JSON and gets the
//! document `mzlab-cli ms2 annotate` prints. A `.wasm` of its own, fetched on the first annotation (`mzlab/web/rust-ms2annot.js`). Errors are JSON
//! `{"error_key", "params"}` strings, as in the engine.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "ms2annot/1";

#[wasm_bindgen]
pub fn version() -> String {
    BRIDGE.to_string()
}

/// The message of a panic goes to a global of the worker (`__mzlabPanic`) before the abort, as in the engine.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        let _ = js_sys::Reflect::set(
            &js_sys::global(),
            &"__mzlabPanic".into(),
            &info.to_string().into(),
        );
    }));
}

/// The `ms2-annot/1` document of `request` (the JSON object the contract of `docs/agenti/ms2-annotate.md` names).
#[wasm_bindgen]
pub fn ms2_annotate(request: &str) -> Result<String, JsValue> {
    mzlab_core::composition::annot_route::route(request)
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
