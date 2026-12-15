//! wasm-bindgen bridge of the SMILES and free-adduct answers of the search box: the full `search/1` route (`mzlab_core::search_box::route`), which `mzlab-cli search`
//! and the app answer too. The light `search` module answers `{"delegate":"ion"}` to a SMILES or a formula with a free adduct (`C9H8O4 [2M+Na]+`) and the page asks
//! this one (`mzlab/web/rust-worker.js`); the module is fetched only then. Errors are JSON `{"error_key", "params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "search-ion/1";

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

/// The search/1 request (`{"text", "hr"?, "pol"?, "scans"?, "rt_range"?, "table"?, "contam"?, "names"?, "tol_*"?}`) → the search/1 answer.
#[wasm_bindgen]
pub fn search_ion(req: &str) -> Result<String, JsValue> {
    mzlab_core::search_box::route(req).map_err(|e| JsValue::from_str(&e.to_json()))
}
