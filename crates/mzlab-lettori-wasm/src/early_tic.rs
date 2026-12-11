//! The provisional TIC of a `.raw` in the `thermo` module: its scan index and scan events alone (`mzlab_core::rawreader::early_tic`), read from the dropped
//! files before the reader is opened whole, so the page draws it before any trailer, log or scan is read (tic-nativo.js, idx-worker.js `early`).
use js_sys::Function;
use wasm_bindgen::prelude::*;

use crate::reading::Members;

/// `rt[n]` then `tic[n]` of the MS1 scans of the `.raw` of the dataset (every scan when none is MS1), as `readers::tic_ms1` of its index; empty when
/// the head of the file cannot say them (the page then reads the index as before).
#[wasm_bindgen]
pub fn early_tic(names: js_sys::Array, sizes: &[f64], read: Function) -> Vec<f64> {
    let names: Vec<String> = names
        .iter()
        .map(|v| v.as_string().unwrap_or_default())
        .collect();
    if names.len() != sizes.len() {
        return Vec::new();
    }
    let sizes = sizes.to_vec();
    let mut fs = Members { names, sizes, read }.fileset();
    mzlab_core::rawreader::early_tic(&mut fs).map_or_else(Vec::new, |(mut rt, tic)| {
        rt.extend(tic);
        rt
    })
}
