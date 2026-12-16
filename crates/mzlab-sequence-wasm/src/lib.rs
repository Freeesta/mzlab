//! wasm-bindgen bridge of the Thermo sequence reader (`mzlab_core::sequence`): the rows of a `.sld` file as the `sequence/1` document of `mzlab-cli file sequence`, which the app
//! answers too. A `.wasm` of its own because the file is rare; fetched when the first `.sld` is dropped (`mzlab/web/rust-sequence.js`). Errors are JSON `{"error_key","params"}`.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "sequence/1";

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

/// The `sequence/1` document of the bytes of a `.sld` file named `name` (the name only goes to the notices).
#[wasm_bindgen]
pub fn sequence(bytes: &[u8], name: &str) -> Result<String, JsValue> {
    mzlab_core::sequence::read(bytes, name)
        .map(|s| mzlab_core::sequence::to_json(&s))
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
