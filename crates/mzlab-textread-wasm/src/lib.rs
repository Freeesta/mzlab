//! wasm-bindgen bridge of the reader of typed text: the route `api/read` (`mzlab_core::textread::route`), which `mzlab-cli ion read` and the app answer too. A `.wasm` of
//! its own because the engine (`motore`) has about 5 KB under its cap; fetched on the first `api/read` request (`mzlab/web/rust-textread.js`). Errors are JSON `{"error_key","params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "textread/1";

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

/// `{"text", "hr"?, "pol"?, "want"?, "ans"?}` -> the `read/1` document of `mzlab-cli ion read`.
#[wasm_bindgen]
pub fn read(input: &str) -> Result<String, JsValue> {
    mzlab_core::textread::route(input).map_err(|e| JsValue::from_str(&e.to_json()))
}
