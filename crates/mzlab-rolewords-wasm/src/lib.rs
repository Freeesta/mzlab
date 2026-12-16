//! wasm-bindgen bridge of the role words of a lab: the samples `model` op with a `roles` key (`mzlab_core::samples::model_route`), which
//! `mzlab-cli sample table --role` and the app answer too. A `.wasm` of its own because `rotte` (which serves the other samples ops) is full;
//! fetched on the first `api/samples/model` request that carries `roles` (`mzlab/web/rust-rolewords.js`). Errors are JSON `{"error_key", "params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "rolewords/1";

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

/// `{"roles":{ROLE:[WORDS]}, "model"?, "files"|"samples"}` → the `model` answer with `role_words` (the log of each word used).
#[wasm_bindgen]
pub fn samples_model(input: &str) -> Result<String, JsValue> {
    mzlab_core::samples::model_route(input).map_err(|e| JsValue::from_str(&e.to_json()))
}

/// `{"names":[...], "candidates"?}` → the blank, QC and wash suggested by the words of the names (`mzlab_core::samples::role_suggest_route`).
#[wasm_bindgen]
pub fn samples_suggest(input: &str) -> Result<String, JsValue> {
    mzlab_core::samples::role_suggest_route(input).map_err(|e| JsValue::from_str(&e.to_json()))
}

/// `{"names":[...]}` → the fields read from each name with their spans, rules and status (`mzlab_core::samples::name_preview_route`).
#[wasm_bindgen]
pub fn samples_preview(input: &str) -> Result<String, JsValue> {
    mzlab_core::samples::name_preview_route(input).map_err(|e| JsValue::from_str(&e.to_json()))
}
