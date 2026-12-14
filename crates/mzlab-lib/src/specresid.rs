//! `residual/1`: one MS2 spectrum (A) minus a scaled reference (B), both binned at nominal mass as `spectrum-compare/1` takes them. A peak of A pairs with
//! one of B at the same bin or shifted by the precursor difference; one non-negative scale is fitted on the pairs; each peak of A is explained, shared
//! (A holds more than `shared_ratio` times the scaled reference: only the excess stays) or left. Site (`.wasm`), app and CLI call `residual_text`.

use crate::speccmp::{list, side_json, side_of, warnings, Side, CE_TOL};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, round, Out, Value};
use mzlab_picchi::sortc::SortC;

/// Defaults: tolerance between bin centres (Da), the ratio above which a matched peak is shared, the left fraction under which no search is offered.
pub const TOL_DA: f64 = 0.0;
pub const SHARED_RATIO: f64 = 2.0;
pub const MIN_LEFT: f64 = 0.2;
/// Two precursors closer than this (Da) are the same ion: no shifted pairs.
const SAME_PRECURSOR: f64 = 0.6;
const NAMES: [&str; 6] = [
    "tol",
    "ce_tol",
    "shared_ratio",
    "min_left",
    "shift",
    "scale",
];

/// The parameters with the names that took their default; `shift` and `scale` are `None` when the engine chooses them.
struct Params {
    tol: f64,
    ce_tol: f64,
    shared_ratio: f64,
    min_left: f64,
    shift: Option<f64>,
    scale: Option<f64>,
    default: Vec<&'static str>,
}

fn params(text: &str) -> Result<Params> {
    let v = if text.trim().is_empty() {
        Value::Obj(Vec::new())
    } else {
        parse(text.as_bytes())?
    };
    let mut got: [Option<f64>; 6] = [None; 6];
    for (k, x) in v.entries() {
        let i = NAMES
            .iter()
            .position(|n| n == k)
            .ok_or_else(|| Error::new("err.spectrum.residual.param").with("name", k.as_str()))?;
        // shift may be negative; the others are zero or more, the ratio at least 1 and the fraction at most 1
        let ok = |t: f64| match NAMES[i] {
            "shift" => t.is_finite(),
            "shared_ratio" => t.is_finite() && t >= 1.0,
            "min_left" => (0.0..=1.0).contains(&t),
            _ => t.is_finite() && t >= 0.0,
        };
        got[i] =
            Some(x.f64().filter(|t| ok(*t)).ok_or_else(|| {
                Error::new("err.spectrum.residual.value").with("name", k.as_str())
            })?);
    }
    let default = (0..4)
        .filter(|&i| got[i].is_none())
        .map(|i| NAMES[i])
        .collect();
    Ok(Params {
        tol: got[0].unwrap_or(TOL_DA),
        ce_tol: got[1].unwrap_or(CE_TOL),
        shared_ratio: got[2].unwrap_or(SHARED_RATIO),
        min_left: got[3].unwrap_or(MIN_LEFT),
        shift: got[4],
        scale: got[5],
        default,
    })
}

/// The shift the shifted pairs use (Da) and where it comes from: given, the nominal precursor difference, or none (same or unknown precursors).
fn shift_of(p: &Params, a: &Side, b: &Side) -> (f64, &'static str) {
    if let Some(s) = p.shift {
        return (s, "given");
    }
    match a.precursor.zip(b.precursor) {
        Some((x, y)) if (x - y).abs() > SAME_PRECURSOR => ((x - y).round(), "precursors"),
        _ => (0.0, "none"),
    }
}

/// One-to-one pairs `(i of A, j of B, shifted)`: the closest first, a direct pair before a shifted one at the same distance, then by bin.
fn pairs(a: &Side, b: &Side, tol: f64, shift: f64) -> Vec<(usize, usize, bool)> {
    let mut c: Vec<(f64, bool, usize, usize)> = Vec::new();
    for (i, &x) in a.bin.iter().enumerate() {
        for (j, &y) in b.bin.iter().enumerate() {
            let d = (x - y).abs();
            if d <= tol + 1e-9 {
                c.push((d, false, i, j));
            }
            let e = (x - y - shift).abs();
            if shift != 0.0 && e <= tol + 1e-9 {
                c.push((e, true, i, j));
            }
        }
    }
    c.sortc_by(|p, q| {
        p.0.total_cmp(&q.0)
            .then(p.1.cmp(&q.1))
            .then(p.2.cmp(&q.2))
            .then(p.3.cmp(&q.3))
    });
    let (mut ua, mut ub) = (vec![false; a.bin.len()], vec![false; b.bin.len()]);
    let mut out = Vec::new();
    for (_, s, i, j) in c {
        if !ua[i] && !ub[j] {
            (ua[i], ub[j]) = (true, true);
            out.push((i, j, s));
        }
    }
    out.sortc_by_key(|p| p.0);
    out
}

/// The least-squares scale of B onto A over the pairs `use_`: sum(a*b) / sum(b*b), zero without pairs.
fn fit(a: &Side, b: &Side, pr: &[(usize, usize, bool)], use_: &[bool]) -> f64 {
    let (mut ab, mut bb) = (0.0, 0.0);
    for (&(i, j, _), _) in pr.iter().zip(use_).filter(|(_, u)| **u) {
        ab += a.y[i] * b.y[j];
        bb += b.y[j] * b.y[j];
    }
    if bb > 0.0 {
        ab / bb
    } else {
        0.0
    }
}

/// The scale, its source and the pairs it used: given, or least squares on the pairs whose ratio A/B is at most `shared_ratio` times the lower median
/// ratio (a large shared peak would pull a plain fit up and hide the other compound).
fn scale_of(
    p: &Params,
    a: &Side,
    b: &Side,
    pr: &[(usize, usize, bool)],
) -> (f64, &'static str, usize) {
    if let Some(s) = p.scale {
        return (s, "given", 0);
    }
    if pr.is_empty() {
        return (0.0, "no_pairs", 0);
    }
    let ratio = |&(i, j, _): &(usize, usize, bool)| a.y[i] / b.y[j];
    let mut r: Vec<f64> = pr.iter().map(ratio).collect();
    r.sortc_by(f64::total_cmp);
    let med = r[(r.len() - 1) / 2];
    let keep: Vec<bool> = pr
        .iter()
        .map(|x| ratio(x) <= p.shared_ratio * med)
        .collect();
    (
        fit(a, b, pr, &keep),
        "fitted",
        keep.iter().filter(|k| **k).count(),
    )
}

/// The row of one peak of A: its pair (if any), the scaled reference, the class and the intensity left.
fn peak_row(
    a: &Side,
    b: &Side,
    i: usize,
    pair: Option<(usize, bool)>,
    s: f64,
    ratio: f64,
) -> (String, f64, usize) {
    let q = a.y[i];
    let mut o = Out::default();
    o.raw("{\"bin\":")
        .num(a.bin[i])
        .raw(",\"mz\":")
        .num(a.mz[i])
        .raw(",\"y\":")
        .num(q);
    let (class, left) = match pair {
        None => {
            o.raw(",\"pair\":null,\"ref_mz\":null,\"ref_y\":null,\"scaled\":null");
            (2, q)
        }
        Some((j, shifted)) => {
            let r = s * b.y[j];
            o.raw(",\"pair\":")
                .str(if shifted { "shifted" } else { "direct" });
            o.raw(",\"ref_mz\":")
                .num(b.mz[j])
                .raw(",\"ref_y\":")
                .num(b.y[j]);
            o.raw(",\"scaled\":").num(round(r, 6));
            if q > ratio * r {
                (1, q - r)
            } else {
                (0, 0.0)
            }
        }
    };
    o.raw(",\"class\":")
        .str(["explained", "shared", "left"][class])
        .raw(",\"left\":")
        .num(round(left, 6))
        .raw("}");
    (o.0, left, class)
}

/// The `residual/1` text of A (`a`, the spectrum) minus B (`b`, the reference), the sides as `spectrum-compare/1` takes them, and the parameters
/// `{"tol","ce_tol","shared_ratio","min_left","shift","scale"}` (any may be missing).
pub fn residual_text(params_json: &str, sides_json: &str) -> Result<String> {
    let p = params(params_json)?;
    let v = parse(sides_json.as_bytes())?;
    let get = |k: &str| {
        v.get(k).ok_or_else(|| {
            Error::new("err.spectrum.compare.input")
                .with("side", k)
                .with("what", "side")
        })
    };
    let (a, b) = (side_of(get("a")?, "a")?, side_of(get("b")?, "b")?);
    for (s, l) in [(&a, "a"), (&b, "b")] {
        if s.bin.is_empty() {
            return Err(Error::new("err.spectrum.compare.empty").with("side", l));
        }
    }
    let (shift, shift_src) = shift_of(&p, &a, &b);
    let pr = pairs(&a, &b, p.tol, shift);
    let (s, scale_src, used) = scale_of(&p, &a, &b, &pr);
    let mut partner: Vec<Option<(usize, bool)>> = vec![None; a.bin.len()];
    pr.iter().for_each(|&(i, j, sh)| partner[i] = Some((j, sh)));
    let (mut rows, mut left, mut counts) = (Vec::new(), 0.0, [0usize; 3]);
    for (i, pair) in partner.iter().enumerate() {
        let (row, l, class) = peak_row(&a, &b, i, *pair, s, p.shared_ratio);
        counts[class] += 1;
        rows.push(row);
        left += l;
    }
    let total = a.total();
    let frac = if total > 0.0 { left / total } else { 0.0 };
    let matched_b: f64 = pr.iter().map(|&(_, j, _)| b.y[j]).sum();
    let matched_a: f64 = pr.iter().map(|&(i, _, _)| a.y[i]).sum();
    let mut o = Out::default();
    o.raw("{\"schema\":\"residual/1\",\"bin\":\"nominal\",\"algorithm\":\"least-squares scale on paired bins, shared peaks refitted out\"");
    write_params(&mut o, &p);
    o.raw(",\"shift\":{\"da\":")
        .num(shift)
        .raw(",\"source\":")
        .str(shift_src)
        .raw("}");
    o.raw(",\"scale\":{\"value\":")
        .num(round(s, 6))
        .raw(",\"source\":")
        .str(scale_src);
    o.raw(",\"pairs_used\":").int(used as i64).raw("}");
    o.raw(",\"n_pairs\":").int(pr.len() as i64);
    o.raw(",\"counts\":{\"explained\":")
        .int(counts[0] as i64)
        .raw(",\"shared\":")
        .int(counts[1] as i64);
    o.raw(",\"left\":").int(counts[2] as i64).raw("}");
    o.raw(",\"left_total\":")
        .num(round(left, 6))
        .raw(",\"left_fraction\":")
        .num(round(frac, 6));
    o.raw(",\"search_offered\":")
        .raw(if frac >= p.min_left { "true" } else { "false" });
    o.raw(",\"a\":");
    side_json(&mut o, &a, matched_a);
    o.raw(",\"b\":");
    side_json(&mut o, &b, matched_b);
    list(&mut o, "peaks", &rows);
    list(&mut o, "warnings", &warnings(&a, &b, p.ce_tol));
    o.raw("}");
    Ok(o.0)
}

fn write_params(o: &mut Out, p: &Params) {
    o.raw(",\"params\":{\"tol\":")
        .num(p.tol)
        .raw(",\"ce_tol\":")
        .num(p.ce_tol);
    o.raw(",\"shared_ratio\":")
        .num(p.shared_ratio)
        .raw(",\"min_left\":")
        .num(p.min_left);
    o.raw(",\"shift\":")
        .opt(p.shift)
        .raw(",\"scale\":")
        .opt(p.scale);
    let d: Vec<String> = p.default.iter().map(|d| format!("\"{d}\"")).collect();
    o.raw(",\"default\":[").raw(&d.join(",")).raw("]}");
}

/// `residual_text` for the browser: the error as the `{error_key, params}` text of every `.wasm`.
pub fn residual_json(params_json: &str, sides_json: &str) -> std::result::Result<String, String> {
    residual_text(params_json, sides_json).map_err(|e| crate::flowmatch::error_json(&e))
}

#[cfg(test)]
#[path = "specresid_tests.rs"]
mod tests;
