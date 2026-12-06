//! `peak_area` of the engine: the measure of the Data view against zero or a line the user sets (`mzlab_core::baseline`), the same JSON
//! bytes as `mzlab-cli peak area`; the page reaches it through `peaks-worker.js` (`QUALITA.peakArea`). `window_end`: where a dragged end of the window
//! goes (`mzlab_core::intwin`, the bytes of `mzlab-cli peak window`, `QUALITA.windowEnd`). `lr_auto_integrate`: every peak of a low-resolution trace
//! (`mzlab_core::peakq_lrauto`, the bytes of `mzlab-cli peak auto-lr`, `QUALITA.lrAuto`). `noise_floor`: the noise with a floor of one ion
//! (`mzlab_core::ionstat`, the bytes of `mzlab-cli peak noise`, `QUALITA.noiseFloor`). `lr_click`: one click on a trace, the nearest apex with its
//! evidence and the junk guard (`mzlab_core::peakq_click`, the bytes of `mzlab-cli peak edges --set click=1`, `QUALITA.click`).

use mzlab_core::area_unit::{lr_auto_json_gated_in, AreaUnit};
use mzlab_core::baseline::{peak_area_json, Baseline};
use mzlab_core::intwin::move_end_json;
use mzlab_core::ionstat::{FloorAsk, FloorParams};
use mzlab_core::ionstat_ions::{floor_json_ions, measure_ions, IonsAsk};
use mzlab_core::manint::edges_json;
use mzlab_core::peakq_click::{lr_click as click, ClickGuard};
use mzlab_core::peakq_lr::LrParams;
use mzlab_core::peakq_lrauto::{lr_auto_integrate as lr_auto, LrAutoParams};
use mzlab_core::shape_gates::ShapeGates;
use wasm_bindgen::prelude::*;

/// The area of the Data view between the times `a` and `b` against zero (`mode` 1), the line `line` = `[t0, y0, t1, y1]` (`mode` 2) or the line between
/// the edges of the window (`mode` 3, `manint::edges_json`): the JSON of `baseline::peak_area_json`, the bytes `mzlab-cli peak area` prints; empty for
/// any other mode or an empty trace.
#[wasm_bindgen]
pub fn peak_area(rt: &[f64], y: &[f64], a: f64, b: f64, mode: u32, line: &[f64]) -> String {
    let base = match (mode, line) {
        (3, _) => return edges_json(rt, y, a, b).unwrap_or_default(),
        (1, _) => Baseline::Zero,
        (2, &[t0, y0, t1, y1]) => Baseline::Line { t0, y0, t1, y1 },
        _ => return String::new(),
    };
    peak_area_json(rt, y, a, b, base).unwrap_or_default()
}

/// The point one end of the window goes to (`intwin::move_end_json`): `cur` that end, `other` the other one, `at` the pointer (NaN: move `step`
/// points, the keyboard), `lo`/`hi` the borders of the neighbouring integrations (NaN: none). Empty when no point is free.
#[wasm_bindgen]
pub fn window_end(
    rt: &[f64],
    cur: f64,
    other: f64,
    at: f64,
    step: i32,
    lo: f64,
    hi: f64,
) -> String {
    let opt = |v: f64| (!v.is_nan()).then_some(v);
    move_end_json(rt, cur, other, opt(at), step as i64, opt(lo), opt(hi)).unwrap_or_default()
}

/// Every peak of a low-resolution trace with its apex between `x0` and `x1` (min): the JSON of `peakq_lrauto::lr_auto_json`, the bytes
/// `mzlab-cli peak auto-lr` prints; `params` = the numbers of the dialog (`LrAutoParams::from_slice`), [6] the area unit, then the shape gates
/// [7] `min_half`, [8] `max_fwhm`, [9] `max_asym` (missing or NaN = off); "E" + `{"error_key","params"}` for a gate out of range (`err.peak.shapeGate`).
#[wasm_bindgen]
pub fn lr_auto_integrate(rt: &[f64], y: &[f64], x0: f64, x1: f64, params: &[f64]) -> String {
    let n = rt.len().min(y.len());
    let mut gates = ShapeGates::default();
    for (i, k) in ["min_half", "max_fwhm", "max_asym"].into_iter().enumerate() {
        match params.get(7 + i).filter(|v| !v.is_nan()) {
            Some(v) if gates.set(k, &v.to_string()) != Some(true) => {
                let e = mzlab_core::error::Error::new("err.peak.shapeGate")
                    .with("name", k)
                    .with("value", v);
                return format!("E{}", e.to_json());
            }
            _ => {}
        }
    }
    let (rt, y) = (&rt[..n], &y[..n]);
    let r = lr_auto(rt, y, x0, x1, LrAutoParams::from_slice(params));
    let checks = gates.lr_checks(rt, y, &r);
    let unit = AreaUnit::from_number(params.get(6).copied());
    lr_auto_json_gated_in(rt, &r, unit, Some((&gates, &checks)))
}

/// The noise of the trace with a floor of one ion and the S/N of a peak (`ionstat::floor_json`, the bytes `mzlab-cli peak noise` prints):
/// `ask` = [from, to, peak start, peak end] (min, NaN = not given), `params` = [one_ion (NaN or < 0 auto, 0 off, cps), sd_weight, min_sn] and, for
/// the opt-in ion scale, [ions (> 0 on), scan type (1 ems, 2 epi, 3 q1, 4 sim, 5 other), fill_ms, dwell_ms, scan_s, step_da, mass_lo, mass_hi]
/// (`IonsAsk::from_slice`; a shorter slice is the cps scale alone);
/// "E" + `{"key"}` when no background point is left.
#[wasm_bindgen]
pub fn noise_floor(rt: &[f64], y: &[f64], ask: &[f64], params: &[f64]) -> String {
    let n = rt.len().min(y.len());
    match measure_ions(
        &rt[..n],
        &y[..n],
        FloorAsk::from_slice(ask),
        FloorParams::from_slice(params),
        IonsAsk::from_slice(params),
    ) {
        Ok((r, ions)) => floor_json_ions(&r, ions.as_ref()),
        Err(key) => format!("E{{\"key\":\"{key}\"}}"),
    }
}

/// `api/manauto`: every peak of every channel of every sample, found by the engine and grouped by time (`manint::auto_text`): `{"windows","log","groups",
/// "unmatched"}`; `params` is `{}` or the engine's numbers; "E" + JSON = the user's error. Here, not in `rotte`: `lr_auto_integrate` is already in this module.
#[wasm_bindgen]
pub fn manual_auto(files: &str, params: &str) -> String {
    match mzlab_core::manint::auto_text(files, params) {
        Ok(json) => json,
        Err(e) => format!("E{}", e.to_json()),
    }
}

/// The internal RT reference of the integrations table (`mzlab_core::manint_rtref`, `peak table --rt-ref`), here because `rtref::measure` already is:
/// the evidence of each sample for `spec` = `MZ@RT[:SPAN]`, the windows moved by it, and the table of `rotte` / `manions` with the column `rt_shift_min`.
/// "E" + JSON = the user's error.
#[wasm_bindgen]
pub fn manual_rtref(files: &str, spec: &str) -> String {
    mzlab_core::manint_rtref::evidence_text(files, spec)
        .unwrap_or_else(|e| format!("E{}", e.to_json()))
}

#[wasm_bindgen]
pub fn manual_rtref_windows(windows: &str, evidence: &str) -> String {
    mzlab_core::manint_rtref::windows_text(windows, evidence)
        .unwrap_or_else(|e| format!("E{}", e.to_json()))
}

#[wasm_bindgen]
pub fn manual_rtref_column(csv: &str, evidence: &str) -> String {
    mzlab_core::manint_rtref::column_text(csv, evidence)
        .unwrap_or_else(|e| format!("E{}", e.to_json()))
}

#[cfg(test)]
#[path = "peak_area_tests.rs"]
mod tests;

/// The click at `at` (min) on a low-resolution trace: the JSON of `peakq_click::Click::to_json`, the bytes `mzlab-cli peak edges --set click=1`
/// prints. `params` = the 5 numbers of the page dialog (`LrParams::from_dialog`), `guard` = [min_points, min_sn, reach, force 0|1]; empty when
/// either slice is short.
#[wasm_bindgen]
pub fn lr_click(
    rt: &[f64],
    y: &[f64],
    at: f64,
    mrm: bool,
    params: &[f64],
    guard: &[f64],
) -> String {
    let (Some(pk), Some(g)) = (LrParams::from_dialog(params), ClickGuard::from_slice(guard)) else {
        return String::new();
    };
    let n = rt.len().min(y.len());
    click(&rt[..n], &y[..n], at, mrm, &pk, &g).to_json()
}

/// The click on the stretch [x0, x1] (min) of a high-resolution trace: the JSON of `peakq_auto_click::HrClick::to_json`, the bytes
/// `mzlab-cli peak auto --set click=1` prints. `params` = [hr_smooth, hr_sn] of the page dialog (`AutoParams::from_dialog`), `guard` = the four
/// numbers of `lr_click` (reach unused); empty when either slice is short.
#[wasm_bindgen]
pub fn hr_click(rt: &[f64], y: &[f64], x0: f64, x1: f64, params: &[f64], guard: &[f64]) -> String {
    let (Some(&[smooth, snr]), Some(g)) = (params.get(..2), ClickGuard::from_slice(guard)) else {
        return String::new();
    };
    let p = mzlab_core::peakq_auto::AutoParams::from_dialog(smooth.max(0.0) as usize, snr);
    mzlab_core::peakq_auto_click::hr_click(rt, y, x0, x1, p, &g).to_json()
}
