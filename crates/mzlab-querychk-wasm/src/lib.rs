//! wasm-bindgen bridge of the library query checks (`mzlab_feat::interp::querychk_route`, `querychecks/1`): the page sends one request object as JSON and gets the
//! document `mzlab-cli ms2 checks` prints. A `.wasm` of its own, fetched on the first check (`mzlab/web/rust-querychk.js`). Errors are JSON
//! `{"error_key", "params"}` strings, as in the engine.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "querychk/1";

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

/// The `querychecks/1` document of `request` (the JSON object `docs/agenti/query-checks.md` names).
#[wasm_bindgen]
pub fn query_checks(request: &str) -> Result<String, JsValue> {
    mzlab_feat::interp::querychk_route::route(request).map_err(|e| JsValue::from_str(&e.to_json()))
}
