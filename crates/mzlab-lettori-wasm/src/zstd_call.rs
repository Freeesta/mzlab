//! The `aperti` module has no zstd decoder: an mzML with zstd arrays calls `globalThis.mzlabZstd(packed, cap)`, which lettori-worker.js sets once the module `zstd` is loaded.
//! Without it the error `err.file.zstd` (detail `zstd module`) goes up, and the worker loads the module and reads the file again.
use js_sys::{Function, Reflect, Uint8Array};
use mzlab_core::error::{Error, Result};
use wasm_bindgen::prelude::*;

fn call(packed: &[u8], cap: u64) -> Result<Vec<u8>> {
    let f = Reflect::get(&js_sys::global(), &JsValue::from_str("mzlabZstd"))
        .ok()
        .and_then(|v| v.dyn_into::<Function>().ok())
        .ok_or_else(|| Error::new("err.file.zstd").with("detail", "zstd module"))?;
    match f.call2(
        &JsValue::NULL,
        &Uint8Array::from(packed),
        &(cap as f64).into(),
    ) {
        Ok(v) => Ok(Uint8Array::new(&v).to_vec()),
        Err(e) => match e.as_string().as_deref() {
            Some("limit") => Err(Error::fixed_limit("zstd array", cap)),
            other => {
                Err(Error::new("err.file.zstd").with("detail", other.unwrap_or("zstd module")))
            }
        },
    }
}

#[wasm_bindgen(start)]
fn install() {
    mzlab_lettori::zstd_hook::set_hook(call);
}
