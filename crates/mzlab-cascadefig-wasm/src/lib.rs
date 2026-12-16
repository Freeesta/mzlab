//! wasm-bindgen bridge of the cascade figure: the SVG text of an `api/mapcascade&sampled=1` answer (`mzlab_core::mapcascade::figure_json`), the same bytes as the
//! app's op and `mzlab-cli trace cascade --figure`. The figure code stays out of the engine .wasm (a size limit); the page loads this module when the figure is
//! saved (`mzlab/web/rust-worker.js`). Errors are JSON `{"error_key", "params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "cascade-figure/1";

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

/// The `api/mapcascade` answer (JSON, asked with `sampled=1`) → the SVG text of the ridgeline.
#[wasm_bindgen]
pub fn cascade_figure(answer: &str) -> Result<String, JsValue> {
    mzlab_core::mapcascade::figure_json::from_answer(answer)
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
