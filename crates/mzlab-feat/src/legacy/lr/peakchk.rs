//! Chromatographic evidence of the cells of a low-resolution Dig. A cell the pipeline marked as detected counts as a peak only when the XIC of its
//! file (m/z of the row ± the tolerance) has a real chromatographic peak at its apex (`peak1d::find_peak`): S/N over the baseline of the far points,
//! FWHM, scans above 5 % of the height, apex after the dead volume and edges inside the run. A cell that fails keeps its area but becomes
//! `CELL_FILLED` (not detected), so a baseline hump, a single spike or the unretained front never makes a product, its persistence or its growth.

use mzlab_core::idxread::{Index, ReadAt};
use mzlab_core::ionstat::{measure, FloorAsk, FloorResult};
use mzlab_core::shape_gates::Check;

use super::detail::xic;
use super::labels::{crit, Crit};
use super::peak1d::{find_peak, smooth};
use super::plan::Settings;
use crate::aligned::{Aligned, CELL_DETECTED, CELL_FILLED};
use crate::legacy::Res;

pub const PEAK: &str = "chromatographic peak";

/// What the XIC says of one detected cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeakQ {
    pub snr: f64,
    /// Full width at half maximum, seconds.
    pub fwhm_s: f64,
    pub points: usize,
    pub apex_rt: f64,
    /// `None` when the cell is a peak, else the first limit it misses.
    pub why: Option<&'static str>,
}

impl PeakQ {
    pub fn ok(&self) -> bool {
        self.why.is_none()
    }
}

/// Why a peak that passed the other limits is rejected by a shape gate (`Settings::gates`).
pub const SHAPE: &str = "fails a shape gate";

/// The limits of `s` (`min_snr`, `max_fwhm_s`, `min_points`, `dead_factor`, `rt_min`) on the peak of the trace `(rt, y)` nearest to `apex`.
pub fn judge(rt: &[f64], y: &[f64], apex: f64, s: &Settings) -> PeakQ {
    judge_gated(rt, y, apex, s).0
}

/// `judge` with the shape gates of `s`: the three checks of the peak (empty while every gate is off or there is no peak); a peak that passes the
/// other limits and misses a gate is rejected with `SHAPE`, its numbers kept.
pub fn judge_gated(rt: &[f64], y: &[f64], apex: f64, s: &Settings) -> (PeakQ, Vec<Check>) {
    let Some(f) = find_peak(rt, y, Some(apex), s.rt_tol_min.max(0.1), 3, s.min_points) else {
        let q = PeakQ {
            snr: 0.0,
            fwhm_s: 0.0,
            points: 0,
            apex_rt: apex,
            why: Some("no signal in the XIC"),
        };
        return (q, Vec::new());
    };
    // S/N, width and edges on the smoothed trace with a noise of its own: the one of `find_peak` counts another peak of the XIC as noise
    let ys = smooth(y, 3);
    let snr = f.height / noise(rt, &ys, f.apex_rt, s.rt_tol_min.max(0.3));
    let ia = rt.iter().position(|&t| t >= f.apex_rt).unwrap_or(0);
    let half = ys[ia] - f.height / 2.0;
    let (mut a, mut b) = (ia, ia);
    while a > 0 && ys[a - 1] >= half {
        a -= 1;
    }
    while b + 1 < ys.len() && ys[b + 1] >= half {
        b += 1;
    }
    let fwhm_s = (rt[b] - rt[a]) * 60.0;
    let why = if f.apex_rt < s.dead_factor * s.rt_min {
        Some("apex in the dead volume")
    } else if snr < s.min_snr {
        Some("S/N too low")
    } else if f.points < s.min_points || b == a {
        Some("too few scans")
    } else if fwhm_s > s.max_fwhm_s {
        Some("too broad for a chromatographic peak")
    } else if a == 0 || b + 1 == ys.len() {
        Some("cut by the start or the end of the run")
    } else {
        None
    };
    // the gates measure the raw trace between the edges of the peak, as `raw xic` and `quant targets` do
    let checks = if s.gates.on() {
        let lo = rt.iter().position(|&t| t >= f.left).unwrap_or(0);
        let hi = rt.iter().rposition(|&t| t <= f.right).unwrap_or(lo);
        s.gates.window_checks(rt, y, lo, hi)
    } else {
        Vec::new()
    };
    let why = why.or_else(|| checks.iter().any(|c| !c.pass).then_some(SHAPE));
    let q = PeakQ {
        snr,
        fwhm_s,
        points: f.points,
        apex_rt: f.apex_rt,
        why,
    };
    (q, checks)
}

/// Noise of the smoothed trace `ys` away from `apex` (farther than `far` min): 1.4826 MAD, or, where most points are at the baseline (a sparse trace
/// of single noise ions, MAD 0), the 90th percentile of the deviations, so another peak of the same XIC never counts as noise.
fn noise(rt: &[f64], ys: &[f64], apex: f64, far: f64) -> f64 {
    let mut v: Vec<f64> = (0..rt.len())
        .filter(|&i| (rt[i] - apex).abs() > far)
        .map(|i| ys[i])
        .collect();
    if v.len() < 10 {
        v = ys.to_vec();
    }
    let q = |v: &mut Vec<f64>, p: f64| {
        mzlab_core::sortc::by(v, |a, b| a.total_cmp(b));
        v.get(((v.len() - 1) as f64 * p).round() as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let base = q(&mut v, 0.5);
    let mut d: Vec<f64> = v.iter().map(|x| (x - base).abs()).collect();
    let mad = 1.4826 * q(&mut d, 0.5);
    let n = if mad > 0.0 { mad } else { q(&mut d, 0.9) };
    if n > 0.0 {
        n
    } else {
        1.0
    }
}

/// The noise floor of one ion (rule R1, `mzlab_core::ionstat::measure`) on the raw XIC `(rt, y)`: the peak window is the apex ± the `far`
/// distance of `noise` (`rt_tol_min`, at least 0.3 min), the background every other point, so `mzlab-cli peak noise` on the same trace with
/// `--rt` set to that window gives the same numbers. `None` when the trace has no point outside the window.
pub fn floor_of(rt: &[f64], y: &[f64], apex: f64, s: &Settings) -> Option<FloorResult> {
    let w = s.rt_tol_min.max(0.3);
    let ask = FloorAsk {
        from: None,
        to: None,
        peak: Some((apex - w, apex + w)),
    };
    measure(rt, y, ask, s.floor()).ok()
}

/// The checks of the cells of the table (`row * n_files + file`), `None` where the cell was not detected or not checked.
#[derive(Debug, Clone, Default)]
pub struct Checks {
    pub q: Vec<Option<PeakQ>>,
    /// S/N of the XIC at the row's RT for the cells with an area but no detected peak (`forced_snr`), only for reporting.
    pub forced: Vec<Option<f64>>,
    /// The one-ion noise floor (R1, `floor_of`) of every cell with a peak check or a forced S/N: evidence only, it never changes a state.
    pub floor: Vec<Option<FloorResult>>,
    /// The shape-gate checks of every checked cell (`judge_gated`), empty while the gates are off.
    pub shape: Vec<Vec<Check>>,
    done: Vec<bool>,
}

impl Checks {
    pub fn new(t: &Aligned) -> Checks {
        Checks {
            q: vec![None; t.len() * t.n_files],
            forced: vec![None; t.len() * t.n_files],
            floor: vec![None; t.len() * t.n_files],
            shape: vec![Vec::new(); t.len() * t.n_files],
            done: vec![false; t.len()],
        }
    }

    pub fn of(&self, t: &Aligned, r: usize, k: usize) -> Option<PeakQ> {
        self.q.get(t.cell(r, k)).copied().flatten()
    }
}

/// Checks the detected cells of `rows` (each row once) and turns the ones that are not peaks into `CELL_FILLED`.
pub fn gate<R: ReadAt>(
    t: &mut Aligned,
    c: &mut Checks,
    rows: &[usize],
    s: &Settings,
    open: &mut dyn FnMut(usize) -> Res<Index<R>>,
) -> Res<()> {
    let mut ix: Vec<Option<Index<R>>> = (0..t.n_files).map(|_| None).collect();
    for &r in rows {
        if c.done[r] {
            continue;
        }
        c.done[r] = true;
        for (k, slot) in ix.iter_mut().enumerate() {
            let cell = t.cell(r, k);
            if t.state[cell] != CELL_DETECTED || !t.apex_rt[cell].is_finite() {
                continue;
            }
            if slot.is_none() {
                *slot = Some(open(k)?);
            }
            let Some(i) = slot.as_mut() else { continue };
            let (rt, y) = xic(i, t.mz[r] - s.tol_da, t.mz[r] + s.tol_da, 0.0)?;
            let (q, checks) = judge_gated(&rt, &y, f64::from(t.apex_rt[cell]), s);
            if !q.ok() {
                t.state[cell] = CELL_FILLED;
            }
            c.shape[cell] = checks;
            c.floor[cell] = floor_of(&rt, &y, q.apex_rt, s);
            c.q[cell] = Some(q);
        }
    }
    Ok(())
}

/// The S/N of the forced cells (an area without a detected peak) of `rows`, at the row's RT: what a reader needs to weigh a point the pipeline
/// integrated without finding a peak there. It changes no state.
pub fn forced_snr<R: ReadAt>(
    t: &Aligned,
    c: &mut Checks,
    rows: &[usize],
    s: &Settings,
    open: &mut dyn FnMut(usize) -> Res<Index<R>>,
) -> Res<()> {
    let mut ix: Vec<Option<Index<R>>> = (0..t.n_files).map(|_| None).collect();
    for &r in rows {
        for (k, slot) in ix.iter_mut().enumerate() {
            let cell = t.cell(r, k);
            if t.state[cell] == CELL_DETECTED
                || c.q[cell].is_some()
                || c.forced[cell].is_some()
                || !t.area[cell].is_finite()
                || t.area[cell] <= 0.0
            {
                continue;
            }
            if slot.is_none() {
                *slot = Some(open(k)?);
            }
            let Some(i) = slot.as_mut() else { continue };
            let (rt, y) = xic(i, t.mz[r] - s.tol_da, t.mz[r] + s.tol_da, 0.0)?;
            let q = judge(&rt, &y, t.rt[r], s);
            c.floor[cell] = floor_of(&rt, &y, q.apex_rt, s);
            c.forced[cell] = Some(q.snr);
        }
    }
    Ok(())
}

/// The S/N of a cell: its peak check when detected (or rejected), else the forced one.
pub fn snr(t: &Aligned, c: &Checks, r: usize, k: usize) -> Option<f64> {
    let i = t.cell(r, k);
    c.q.get(i)
        .copied()
        .flatten()
        .map(|q| q.snr)
        .or_else(|| c.forced.get(i).copied().flatten())
}

/// The limits in words (the shape gates only when set, so the words of the defaults stay).
pub fn limits(s: &Settings) -> String {
    let g = &s.gates;
    let mut gates = String::new();
    if g.min_half > 0 {
        gates += &format!(", ≥ {} scans over half height", g.min_half);
    }
    if g.max_fwhm > 0.0 {
        gates += &format!(", half-height width ≤ {} s", super::labels::g(g.max_fwhm));
    }
    if g.max_asym > 0.0 {
        gates += &format!(", asymmetry ≤ {}", super::labels::g(g.max_asym));
    }
    format!(
        "S/N ≥ {}, FWHM ≤ {} s, ≥ {} scans, apex after {:.2} min{gates}",
        super::labels::g(s.min_snr),
        super::labels::g(s.max_fwhm_s),
        s.min_points,
        s.dead_factor * s.rt_min
    )
}

/// The criterion of a row: pass when at least one cell is a chromatographic peak, with the best one (or the best rejected one) in words.
pub fn criterion(
    t: &Aligned,
    c: &Checks,
    r: Option<usize>,
    s: &Settings,
    labels: &[String],
) -> Option<Crit> {
    let r = r?;
    let qs: Vec<(usize, PeakQ)> = (0..t.n_files)
        .filter_map(|k| c.of(t, r, k).map(|q| (k, q)))
        .collect();
    if qs.is_empty() {
        return None;
    }
    let good = qs.iter().filter(|x| x.1.ok()).count();
    let best = qs
        .iter()
        .filter(|x| x.1.ok() || good == 0)
        .max_by(|a, b| a.1.snr.total_cmp(&b.1.snr))?;
    let q = best.1;
    let what = format!(
        "S/N {:.0}, FWHM {:.0} s, {} scans, apex {:.2} min in {}",
        q.snr, q.fwhm_s, q.points, q.apex_rt, labels[best.0]
    );
    let text = if good > 0 {
        format!(
            "peak in {good} of the {} cells the pipeline found ({}); best: {what}",
            qs.len(),
            limits(s)
        )
    } else {
        // a gate names the checks it failed, with their numbers
        let failed: Vec<String> = c.shape[t.cell(r, best.0)]
            .iter()
            .filter(|x| !x.pass && q.why == Some(SHAPE))
            .map(|x| x.phrase())
            .collect();
        let why = match failed.is_empty() {
            true => q.why.unwrap_or("").to_string(),
            false => format!("{} ({})", SHAPE, failed.join(", ")),
        };
        format!(
            "none of the {} cells the pipeline found is a chromatographic peak ({}): {why} ({what})",
            qs.len(),
            limits(s),
        )
    };
    Some(crit(PEAK, if good > 0 { "pass" } else { "fail" }, text))
}

#[cfg(test)]
#[path = "peakchk_tests.rs"]
mod tests;
