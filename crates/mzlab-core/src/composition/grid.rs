//! The grid of `compose`: the ranges of the elements other than C and H, narrowed to the parent formula and to the ion mass, then counted
//! against the limit, which gives the number of rows; then the walk over the rows that finds the C and H counts closing the mass. The mass cut,
//! the rows skipped as too heavy and the carbon runs drop only what could never be a hit, so they change no answer (`tests/composition_cut.rs`).

use super::{sym_mass, Ranges, MAX_GRID};
use crate::elements::Formula;
use crate::error::{Error, Result};

/// Narrows `els` to the parent and, with `limit` (ion mass + tolerance), to the mass, and gives the number of rows; a grid still over `MAX_GRID` is an error with its size and the limit.
pub(super) fn narrow(
    els: &mut Ranges,
    parent: Option<&Formula>,
    limit: Option<f64>,
) -> Result<u64> {
    if let Some(p) = parent {
        for (sym, r) in els.iter_mut() {
            let hi = p
                .iter()
                .find(|(e, _)| e == sym)
                .map_or(0, |(_, n)| *n as i64);
            *r = (r.0.min(hi), r.1.min(hi));
        }
        els.retain(|(_, r)| r.1 >= r.0);
    }
    let others = els.iter_mut().filter(|(s, _)| s != "C" && s != "H");
    let mut size: u64 = 1;
    for (sym, r) in others {
        // a row is a hit only if the ion mass minus its mass is at least -tolerance, and C and H only add mass: one atom more is kept for rounding
        let (m, top) = (
            sym_mass(sym),
            limit.map_or(f64::INFINITY, |l| (l / sym_mass(sym)).floor() + 1.0),
        );
        if m > 0.0 && top < r.1 as f64 {
            r.1 = (top as i64).max(r.0);
        }
        size = size.saturating_mul((r.1 - r.0 + 1) as u64);
    }
    if size > MAX_GRID {
        return Err(Error::new("err.comp.many")
            .with("n", size)
            .with("max", MAX_GRID));
    }
    Ok(size)
}

/// What the walk over the grid needs: the ion mass `t` and the tolerance in Da, the hydrogen mass, the C and H ranges, and the range and mass of
/// every other element in grid order.
pub(super) struct Walk<'a> {
    pub t: f64,
    pub tol_da: f64,
    pub mh: f64,
    pub c: (i64, i64),
    pub h: (i64, i64),
    pub ranges: &'a [(i64, i64)],
    pub masses: &'a [f64],
}

/// The hits of the grid, (carbons, hydrogens, mass error), and their rows (the counts of the other elements, `ranges.len()` per hit), in grid
/// order with the last element stepping fastest. With `fast`, a row of the last element whose remaining mass is below `-tol` ends that element's
/// run (masses are positive, so every later row of the run is lighter still) and only the carbon runs of `carbon_runs` are tested; without it
/// every row and every carbon count is tested, the reference of `tests/composition_cut.rs`.
pub(super) fn hits(w: &Walk, fast: bool) -> (Vec<(i64, i64, f64)>, Vec<i64>) {
    let (no, mh, tol_da) = (w.ranges.len(), w.mh, w.tol_da);
    let (mut hits, mut rows, mut runs) = (vec![], vec![], vec![]);
    let mut cur: Vec<i64> = w.ranges.iter().map(|r| r.0).collect();
    // pre[k] = the first k terms of the dot product added up in order: stepping a digit only redoes the tail of the sum, with the same roundings;
    // the last term is added in the inner loop, so the remaining mass has the bits of the full sum
    let last = no.saturating_sub(1);
    let mut pre = vec![0.0f64; no.max(1)];
    for k in 0..last {
        pre[k + 1] = pre[k] + cur[k] as f64 * w.masses[k];
    }
    // low[k] = the mass of the digits from k on at their minimum
    let mut low = vec![0.0f64; no + 1];
    for k in (0..no).rev() {
        low[k] = low[k + 1] + w.ranges[k].0 as f64 * w.masses[k];
    }
    let r_top = mh * w.h.1 as f64 + 12.0 * w.c.1 as f64 + tol_da;
    let inner = if no == 0 { (0, 0) } else { w.ranges[last] };
    loop {
        for n in inner.0..=inner.1 {
            let r = if no == 0 {
                w.t
            } else {
                cur[last] = n;
                w.t - (pre[last] + n as f64 * w.masses[last])
            };
            if r < -tol_da && fast {
                break;
            }
            if r >= -tol_da && r <= r_top {
                let clo = (w.c.0 as f64).max(ceil_f((r - mh * w.h.1 as f64 - tol_da) / 12.0));
                let chi = (w.c.1 as f64).min(floor_f((r + tol_da - mh * w.h.0 as f64) / 12.0));
                carbon_runs((r, mh), (clo, chi), tol_da, fast, &mut runs);
                for cm in runs.iter().flat_map(|&(a, b)| a..=b) {
                    let h0 = (r - 12.0 * cm as f64) / mh;
                    for d in [-1i64, 0, 1] {
                        let h = even_f(h0) as i64 + d;
                        let err = r - 12.0 * cm as f64 - h as f64 * mh;
                        if err.abs() <= tol_da && h >= w.h.0 && h <= w.h.1 {
                            hits.push((cm, h, err));
                            rows.extend_from_slice(&cur);
                        }
                    }
                }
            }
        }
        // the next combination of the outer digits, or the end of the grid
        let mut d = last;
        loop {
            if d == 0 {
                return (hits, rows);
            }
            d -= 1;
            if cur[d] < w.ranges[d].1 {
                cur[d] += 1;
                for k in d..last {
                    pre[k + 1] = pre[k] + cur[k] as f64 * w.masses[k];
                }
                // with this digit and the later ones at their minimum the row is already over the ion mass: so is every row up to the next
                // step of an earlier digit (the 1e-6 Da margin covers the other order of the sum)
                if !(fast && w.t - pre[d + 1] - low[d + 1] < -tol_da - 1e-6) {
                    break;
                }
            }
            cur[d] = w.ranges[d].0;
        }
    }
}

/// The carbon counts of one grid row worth the hydrogen test, as rising runs: all of `clo..=chi`, or with `fast` and a tolerance under 0.25 Da
/// only the counts where `(r - 12 c) / m_H` lies within the tolerance of a whole number. That fraction moves by `q = 12 (m_H - 1) / m_H` per
/// carbon, so the hits of a row sit in one short run per whole number `j`. The margin keeps the runs a superset of the hits of the full loop,
/// and the runs never overlap, so the hits come in the same order (`Opts::uncut` runs the full loop; `tests/composition_cut.rs`).
pub(super) fn carbon_runs(
    (r, mh): (f64, f64),
    (clo, chi): (f64, f64),
    tol_da: f64,
    fast: bool,
    out: &mut Vec<(i64, i64)>,
) {
    out.clear();
    if clo > chi {
        return;
    }
    if !fast || tol_da >= 0.25 {
        out.push((clo as i64, chi as i64));
        return;
    }
    let q = 12.0 * (mh - 1.0) / mh;
    let (w, g0, iq) = (tol_da / mh + 1e-6, r * (1.0 / mh), 1.0 / q);
    // the margin `w` covers every rounding here (the products by 1 / m_H and 1 / q included); the divisions by constants leave the row loop
    let (mut j, jhi) = (ceil_f(g0 + q * clo - w), floor_f(g0 + q * chi + w));
    while j <= jhi {
        let a = ceil_f((j - g0 - w) * iq).max(clo);
        let b = floor_f((j - g0 + w) * iq).min(chi);
        if a <= b {
            out.push((a as i64, b as i64));
        }
        j += 1.0;
    }
}

/// 1.5 * 2^52: adding and taking it away again rounds a float of magnitude under 2^51 to the nearest whole number, ties to even.
const MAGIC: f64 = 6_755_399_441_055_744.0;

/// `x.round_ties_even()` without the library call (x86-64 has no rounding instruction before SSE4.1, and the grid rounds per row): the same
/// value for every `x` (a zero may come out as +0), through `MAGIC` under 2^51 and the library above it.
fn even_f(x: f64) -> f64 {
    if x.abs() < 2_251_799_813_685_248.0 {
        (x + MAGIC) - MAGIC
    } else {
        x.round_ties_even()
    }
}

/// `x.ceil()`, as `even_f`.
fn ceil_f(x: f64) -> f64 {
    let y = even_f(x);
    if y < x {
        y + 1.0
    } else {
        y
    }
}

/// `x.floor()`, as `even_f`.
fn floor_f(x: f64) -> f64 {
    let y = even_f(x);
    if y > x {
        y - 1.0
    } else {
        y
    }
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
