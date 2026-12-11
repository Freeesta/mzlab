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

/// The first window on the `.raw` of the dataset from one reading of its head (`mzlab_core::rawreader::first`): `n`, `rt[n]`, `tic[n]` as doubles,
/// then the bytes of `early_scan/1` of scan `k` (`k` < 0: the scan nearest to `rt`, or with `rt` not a number the one at the apex of the TIC), none
/// when that scan is left to the reader. Empty when the head cannot say the TIC.
#[wasm_bindgen]
pub fn early_first(
    names: js_sys::Array,
    sizes: &[f64],
    read: Function,
    k: i32,
    rt: f64,
    on_tic: JsValue,
) -> Vec<u8> {
    let names: Vec<String> = names
        .iter()
        .map(|v| v.as_string().unwrap_or_default())
        .collect();
    if names.len() != sizes.len() {
        return Vec::new();
    }
    let sizes = sizes.to_vec();
    let mut fs = Members { names, sizes, read }.fileset();
    use mzlab_core::rawreader::Which;
    let which = match usize::try_from(k) {
        Ok(k) => Which::K(k),
        Err(_) if rt.is_nan() => Which::Apex,
        Err(_) => Which::Rt(rt),
    };
    let mut tell = |rt: &[f64], tic: &[f64]| {
        if let Some(f) = on_tic.dyn_ref::<Function>() {
            let v: Vec<f64> = rt.iter().chain(tic).copied().collect();
            let _ = f.call1(&JsValue::NULL, &js_sys::Float64Array::from(&v[..]));
        }
    };
    let Some(f) = mzlab_core::rawreader::first(&mut fs, which, &mut tell) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(8 + 16 * f.rt.len() + f.scan.as_ref().map_or(0, Vec::len));
    out.extend_from_slice(&(f.rt.len() as f64).to_le_bytes());
    f.rt.iter()
        .chain(&f.tic)
        .for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
    out.extend_from_slice(f.scan.as_deref().unwrap_or_default());
    out
}
