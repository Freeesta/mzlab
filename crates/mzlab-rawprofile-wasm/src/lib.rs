//! wasm-bindgen bridge of `raw profile` (`mzlab_core::rawprofile`, `docs/agenti/raw-profile.md`): the `/api/rawxic` answers of the files of a series
//! (one mass), ordered by the times of a `samples/1` document, with the shape class of each series. A `.wasm` of its own, so that `rawxic` keeps
//! its size; fetched by the worker of the engine on the first request (`rawProfile` of `mzlab/web/rust-raw.js`). Errors are JSON `{"error_key", "params"}` strings.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "rawprofile/1";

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

/// `answers` = `[{"file", "answer"}]` (each `answer` the `/api/rawxic` text of one sample), `samples` a `samples/1` text, `query` the shape keys
/// (`quantity`, `rho_min`, `end_frac`, `inner_frac`, `flat_ratio`): the `raw-profile/1` document whose `quantity`, `shape_set`, `rows` and `series`
/// are the bytes `mzlab-cli raw profile` prints (`rawprofile::route_json`).
#[wasm_bindgen]
pub fn raw_profile(answers: &str, samples: &str, query: &str) -> Result<String, JsValue> {
    mzlab_core::rawprofile::route_json(answers, samples, query)
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
