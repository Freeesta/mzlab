//! Automatic background of a chromatogram for the page (grafici.js through qualita.js): wasm-bindgen wrapper of `mzlab_core::chrom_background`.

use wasm_bindgen::prelude::*;

/// The steadiest flat window of a trace (`chrom_background::flat_window`): `[first index, end index (exclusive), median]` into `out`.
/// `win_frac` = window width as a fraction of the run (0 = the default), `min_pts` = smallest window (0 = the default). Returns 3, or 0 when the trace is too short.
#[wasm_bindgen]
pub fn flat_window(y: &[f64], win_frac: f64, min_pts: u32, out: &mut [f64]) -> u32 {
    let mut p = mzlab_core::chrom_background::BackgroundParams::default();
    if win_frac > 0.0 {
        p.win_frac = win_frac;
    }
    if min_pts > 0 {
        p.min_pts = min_pts as usize;
    }
    match (
        mzlab_core::chrom_background::flat_window(y, &p),
        out.get_mut(..3),
    ) {
        (Some((s, e, m)), Some(o)) => {
            o.copy_from_slice(&[s as f64, e as f64, m]);
            3
        }
        _ => 0,
    }
}

/// Background correction of a chromatogram trace (`trace_fondo::apply`): `params` = `[mode, w, zd (NaN = default), a0, a1, b0, b1]` (mode 1 auto, 2 mean, 3 median, 4 line).
/// `out` = 8 header values, then the corrected `y` (never clipped): `[has levels, level, level 2 (NaN), has baseline, baseline min, baseline max, zone end (NaN), 0]`.
/// Returns 1, or 0 when no background applies (mode none, trace too short, `out` too small).
#[wasm_bindgen]
pub fn trace_fondo(x: &[f64], y: &[f64], params: &[f64], out: &mut [f64]) -> u32 {
    use mzlab_core::{trace_fondo::apply, trace_fondo_spec::from_slice};
    let Some(c) = from_slice(params).and_then(|f| apply(x, y, &f)) else {
        return 0;
    };
    let Some((head, body)) = out
        .split_at_mut_checked(8)
        .filter(|(_, b)| b.len() >= c.y.len())
    else {
        return 0;
    };
    let l = c.levels;
    let b = c.baseline;
    head.copy_from_slice(&[
        l.is_some() as u8 as f64,
        l.map_or(f64::NAN, |l| l.0),
        l.and_then(|l| l.1).unwrap_or(f64::NAN),
        b.is_some() as u8 as f64,
        b.map_or(f64::NAN, |b| b.0),
        b.map_or(f64::NAN, |b| b.1),
        c.zone_end.unwrap_or(f64::NAN),
        0.0,
    ]);
    body[..c.y.len()].copy_from_slice(&c.y);
    1
}

/// End (min from the first scan) of the solvent front of a trace (`trace_fondo::front`), NaN when there is none.
#[wasm_bindgen]
pub fn fondo_front(x: &[f64], y: &[f64]) -> f64 {
    mzlab_core::trace_fondo::front(x, y).unwrap_or(f64::NAN)
}
