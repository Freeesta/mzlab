//! wasm-bindgen bridge of the command part of the search box: the `cmd-fuzzy/1` route (`mzlab_core::cmdfuzzy::route`), which the app answers too.
//! A `.wasm` of its own: inside the engine it grew `mzlab-wasm` by 14.6 kB, over its tolerated size, and inside `search` it went over that
//! module's cap; fetched on the first `api/cmd_fuzzy` request (`mzlab/web/rust-worker.js`). Errors are JSON `{"error_key", "params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "cmd-fuzzy/1";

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

/// The cmd-fuzzy/1 request (the texts of the commands the page shows and its recent ids) → the cmd-fuzzy/1 answer.
#[wasm_bindgen]
pub fn search_commands(req: &str) -> Result<String, JsValue> {
    mzlab_core::cmdfuzzy::route(req).map_err(|e| JsValue::from_str(&e.to_json()))
}
