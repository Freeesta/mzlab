//! wasm-bindgen bridge of the pairing check of a samples/1 with the files of a series: the samples `pair` op (`mzlab_core::samples::pair_route`), which
//! `mzlab-cli sample pair --json` and the app answer too, so the page shows the choices of the transformation-product steps before a run. A `.wasm` of
//! its own because inside `rolewords` it grew that module by more than 10 % and `rotte` is full; fetched on the first `api/samples/pair` request
//! (`mzlab/web/rust-rolewords.js`). Errors are JSON `{"error_key", "params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "samplepair/1";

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

/// `{"samples": TEXT, "files": [NAMES], "roles"?}` → the `sample-pair/1` of `mzlab-cli sample pair --json`.
#[wasm_bindgen]
pub fn samples_pair(input: &str) -> Result<String, JsValue> {
    mzlab_core::samples::pair_route(input).map_err(|e| JsValue::from_str(&e.to_json()))
}
