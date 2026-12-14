//! Automatic background of a chromatogram for the page (grafici.js through qualita.js): wasm-bindgen wrappers of `mzlab_core::peakq::page_kernels`
//! (`chrom_background`, `trace_fondo`), one body with the app's `rpc` op `peaks`.

use wasm_bindgen::prelude::*;

/// The steadiest flat window of a trace into `out[0..3]` (`page_kernels::flat_window`); 3, or 0 when the trace is too short.
#[wasm_bindgen]
pub fn flat_window(y: &[f64], win_frac: f64, min_pts: u32, out: &mut [f64]) -> u32 {
    mzlab_core::peakq::page_kernels::flat_window(y, win_frac, min_pts, out)
}

/// Background correction of a chromatogram trace into `out` (8 header values, then `y`; `page_kernels::trace_fondo`); 1, or 0 when none applies.
#[wasm_bindgen]
pub fn trace_fondo(x: &[f64], y: &[f64], params: &[f64], out: &mut [f64]) -> u32 {
    mzlab_core::peakq::page_kernels::trace_fondo(x, y, params, out)
}

/// End (min from the first scan) of the solvent front of a trace, NaN when there is none (`page_kernels::fondo_front`).
#[wasm_bindgen]
pub fn fondo_front(x: &[f64], y: &[f64]) -> f64 {
    mzlab_core::peakq::page_kernels::fondo_front(x, y)
}
