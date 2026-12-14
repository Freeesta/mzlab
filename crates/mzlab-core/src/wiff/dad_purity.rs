//! UV peak purity of the DAD (`/api/uvpurity`, `mzlab-cli dad purity`, `dad-purity/1`): the spectra across one chromatographic peak against the apex
//! spectrum, as the Peak Purity of Xcalibur. The baseline is the straight line between the two edge spectra; each row above `min_rel` of the apex height
//! gets its cosine to the apex and the angle in degrees, next to a threshold angle (a typed one, or the noise one: the angle that noise alone gives).
//! No verdict is hidden: the curve, the threshold of each point and the counts are in the document.

use super::dad::DadData;
use crate::error::{Error, Result};
use crate::json::{parse, round, Out};

/// The least noise threshold in degrees: a noiseless (synthetic or smoothed) trace still leaves the rounding of its stored values, and an angle below
/// a hundredth of a degree is never a second compound.
const FLOOR_DEG: f64 = 0.01;

/// The parameters of `--set` with their defaults: the least height compared (share of the apex), the threshold angle (0 = from the noise), and the
/// margin of the noise threshold over the angle noise gives on average (the length of a noise vector of ~100 values varies by a few percent).
pub const PARAMS: [(&str, f64); 3] = [
    ("min_rel", 0.1),
    ("threshold_deg", 0.0),
    ("noise_factor", 1.5),
];

/// The window, the wavelength range and the parameters of one request.
pub struct Ask {
    pub rt0: f64,
    pub rt1: f64,
    pub nm0: f64,
    pub nm1: f64,
    /// `{"min_rel":..,"threshold_deg":..}` (any may be missing).
    pub set: String,
}

fn bad(name: &str) -> Error {
    Error::new("err.dad.purityValue").with("name", name)
}

/// The parameter values and the names the request gave.
fn params(text: &str) -> Result<([f64; 3], Vec<&'static str>)> {
    let mut out = [PARAMS[0].1, PARAMS[1].1, PARAMS[2].1];
    let mut given = Vec::new();
    if text.trim().is_empty() {
        return Ok((out, given));
    }
    let v = parse(text.as_bytes())?;
    for (k, x) in v.entries() {
        let i = PARAMS
            .iter()
            .position(|(n, _)| n == k)
            .ok_or_else(|| Error::new("err.dad.purityParam").with("name", k.as_str()))?;
        let n = x
            .f64()
            .filter(|n| n.is_finite() && *n >= 0.0)
            .ok_or_else(|| bad(PARAMS[i].0))?;
        if (i == 0 && n >= 1.0) || (i == 1 && n >= 90.0) || (i == 2 && !(1.0..=10.0).contains(&n)) {
            return Err(bad(PARAMS[i].0));
        }
        out[i] = n;
        given.push(PARAMS[i].0);
    }
    Ok((out, given))
}

/// The rows of `dad` in the window and the columns in the wavelength range (the whole range when a bound is not finite).
fn span(dad: &DadData, a: &Ask) -> Result<(Vec<usize>, Vec<usize>)> {
    let (lo, hi) = (a.rt0.min(a.rt1), a.rt0.max(a.rt1));
    if !lo.is_finite() || !hi.is_finite() {
        return Err(bad("rt"));
    }
    let rows: Vec<usize> = (0..dad.points().min(dad.time_min.len()))
        .filter(|&i| dad.time_min[i] >= lo - 1e-9 && dad.time_min[i] <= hi + 1e-9)
        .collect();
    let (n0, n1) = if a.nm0.is_finite() && a.nm1.is_finite() {
        (a.nm0.min(a.nm1), a.nm0.max(a.nm1))
    } else {
        (f64::NEG_INFINITY, f64::INFINITY)
    };
    let cols: Vec<usize> = (0..dad.channels())
        .filter(|&j| {
            dad.wavelengths_nm
                .get(j)
                .is_some_and(|w| *w >= n0 - 1e-9 && *w <= n1 + 1e-9)
        })
        .collect();
    if rows.len() < 3 {
        return Err(Error::new("err.dad.purityRows").with("n", rows.len().to_string()));
    }
    if cols.len() < 3 {
        return Err(Error::new("err.dad.purityNm").with("n", cols.len().to_string()));
    }
    Ok((rows, cols))
}

/// The spectra of the rows less the baseline (straight line in time between the first and the last row), over the columns.
fn corrected(dad: &DadData, rows: &[usize], cols: &[usize]) -> Vec<Vec<f64>> {
    let at = |i: usize, j: usize| {
        dad.spectrum_at(i)
            .and_then(|s| s.get(j))
            .map_or(0.0, |v| f64::from(*v))
    };
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    let (t0, t1) = (dad.time_min[first], dad.time_min[last]);
    rows.iter()
        .map(|&i| {
            let f = if t1 > t0 {
                (dad.time_min[i] - t0) / (t1 - t0)
            } else {
                0.0
            };
            cols.iter()
                .map(|&j| at(i, j) - (at(first, j) + f * (at(last, j) - at(first, j))))
                .collect()
        })
        .collect()
}

/// The noise of one absorbance value (mAU): the median absolute second difference along the wavelengths of the two edge spectra, as a standard
/// deviation (x 1.4826 / sqrt(6)). A smooth band has small second differences, so the noise is what is left.
fn noise(dad: &DadData, rows: &[usize], cols: &[usize]) -> f64 {
    let mut d: Vec<f64> = Vec::new();
    for &i in [rows[0], rows[rows.len() - 1]].iter() {
        let s = dad.spectrum_at(i).unwrap_or(&[]);
        let v = |j: usize| s.get(j).map_or(0.0, |x| f64::from(*x));
        for w in cols.windows(3) {
            d.push((v(w[0]) - 2.0 * v(w[1]) + v(w[2])).abs());
        }
    }
    crate::sortc::slice_by(&mut d, |a, b| a.total_cmp(b));
    let med = if d.is_empty() { 0.0 } else { d[d.len() / 2] };
    med * 1.4826 / 6f64.sqrt()
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// One row of the curve: time, height (sum over the columns), cosine to the apex, angle and threshold in degrees, compared, over the threshold.
struct Point {
    rt: f64,
    height: f64,
    cos: f64,
    angle: f64,
    threshold: f64,
    compared: bool,
}

/// The points of the curve and the index of the apex row.
fn points(
    dad: &DadData,
    rows: &[usize],
    spectra: &[Vec<f64>],
    sigma: f64,
    p: [f64; 3],
) -> (Vec<Point>, usize) {
    let height: Vec<f64> = spectra.iter().map(|s| s.iter().sum()).collect();
    let apex = (0..height.len()).fold(0, |b, i| if height[i] > height[b] { i } else { b });
    let (ap, na) = (&spectra[apex], norm(&spectra[apex]));
    let n = (spectra[apex].len() as f64).sqrt();
    let pts = spectra
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let ns = norm(s);
            let cos = if ns > 0.0 && na > 0.0 {
                (s.iter().zip(ap).map(|(a, b)| a * b).sum::<f64>() / (ns * na)).clamp(-1.0, 1.0)
            } else {
                0.0
            };
            // the angle noise alone gives a spectrum of norm x (its own noise and that of the two edge rows of the baseline, weighted by where the row
            // sits between them); the two spectra add in quadrature, times the margin
            let f = |k: usize| {
                if rows.len() > 1 {
                    k as f64 / (rows.len() - 1) as f64
                } else {
                    0.0
                }
            };
            let spread = |k: usize| (1.0 + f(k).powi(2) + (1.0 - f(k)).powi(2)).sqrt();
            let noise_rad = |x: f64, k: usize| {
                if x > 0.0 {
                    libm::atan(sigma * spread(k) * n / x)
                } else {
                    std::f64::consts::FRAC_PI_2
                }
            };
            let both = libm::hypot(noise_rad(ns, k), noise_rad(na, apex)) * p[2];
            Point {
                rt: dad.time_min[rows[k]],
                height: height[k],
                cos,
                angle: libm::acos(cos).to_degrees(),
                threshold: if p[1] > 0.0 {
                    p[1]
                } else {
                    both.to_degrees().clamp(FLOOR_DEG, 90.0)
                },
                compared: height[apex] > 0.0 && height[k] >= p[0] * height[apex],
            }
        })
        .collect();
    (pts, apex)
}

/// `dad-purity/1` of the peak `a.rt0`..`a.rt1` of `dad`.
pub fn purity_json(dad: &DadData, a: &Ask) -> Result<String> {
    let (p, given) = params(&a.set)?;
    let (rows, cols) = span(dad, a)?;
    let spectra = corrected(dad, &rows, &cols);
    let sigma = noise(dad, &rows, &cols);
    let (pts, apex) = points(dad, &rows, &spectra, sigma, p);
    if pts[apex].height <= 0.0 {
        return Err(Error::new("err.dad.purityFlat"));
    }
    let cmp: Vec<&Point> = pts.iter().filter(|q| q.compared).collect();
    let over = cmp.iter().filter(|q| q.angle > q.threshold).count();
    let mut o = Out::default();
    o.raw("{\"schema\":\"dad-purity/1\",\"params\":[");
    write_params(&mut o, &p, &given);
    let wl = |j: usize| dad.wavelengths_nm[cols[j]];
    o.raw("],\"rt0\":")
        .num(round(pts[0].rt, 5))
        .raw(",\"rt1\":")
        .num(round(pts[pts.len() - 1].rt, 5));
    o.raw(",\"apex_rt\":")
        .num(round(pts[apex].rt, 5))
        .raw(",\"nm0\":")
        .num(wl(0))
        .raw(",\"nm1\":")
        .num(wl(cols.len() - 1));
    o.raw(",\"n_wavelengths\":")
        .int(cols.len() as i64)
        .raw(",\"noise_mau\":")
        .num(round(sigma, 6));
    o.raw(",\"threshold\":")
        .str(if p[1] > 0.0 { "given" } else { "noise" });
    write_summary(&mut o, &cmp, over);
    write_points(&mut o, &pts);
    let mut w = Vec::new();
    if cmp.len() < 5 {
        w.push("few_points");
    }
    o.raw("],\"warnings\":[")
        .raw(
            &w.iter()
                .map(|x| format!("\"{x}\""))
                .collect::<Vec<_>>()
                .join(","),
        )
        .raw("]}");
    Ok(o.0)
}

/// The summary: compared points, those over their threshold, the least similarity, the widest angle and the threshold at that point.
fn write_summary(o: &mut Out, cmp: &[&Point], over: usize) {
    let worst = cmp.iter().fold(None::<&Point>, |b, q| match b {
        Some(x) if x.angle >= q.angle => Some(x),
        _ => Some(q),
    });
    o.raw(",\"summary\":{\"n_compared\":")
        .int(cmp.len() as i64)
        .raw(",\"n_over\":")
        .int(over as i64);
    o.raw(",\"min_similarity\":")
        .opt(worst.map(|q| round(q.cos, 6)));
    o.raw(",\"max_angle_deg\":")
        .opt(worst.map(|q| round(q.angle, 3)));
    o.raw(",\"threshold_at_max_deg\":")
        .opt(worst.map(|q| round(q.threshold, 3)))
        .raw("}");
}

#[cfg(test)]
#[path = "dad_purity_tests.rs"]
mod tests;

/// The `params` members: each value with its source.
fn write_params(o: &mut Out, p: &[f64; 3], given: &[&str]) {
    for (i, (name, _)) in PARAMS.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" })
            .raw("{\"name\":")
            .str(name)
            .raw(",\"value\":")
            .num(p[i]);
        o.raw(",\"source\":")
            .str(if given.contains(name) {
                "given"
            } else {
                "default"
            })
            .raw("}");
    }
}

/// The `points` array, one object per row of the peak.
fn write_points(o: &mut Out, pts: &[Point]) {
    o.raw(",\"points\":[");
    for (k, q) in pts.iter().enumerate() {
        o.raw(if k > 0 { "," } else { "" })
            .raw("{\"rt\":")
            .num(round(q.rt, 5))
            .raw(",\"height\":")
            .num(round(q.height, 4));
        o.raw(",\"similarity\":")
            .num(round(q.cos, 6))
            .raw(",\"angle_deg\":")
            .num(round(q.angle, 3));
        o.raw(",\"threshold_deg\":")
            .num(round(q.threshold, 3))
            .raw(",\"compared\":")
            .raw(if q.compared { "true" } else { "false" });
        o.raw(",\"over\":")
            .raw(if q.compared && q.angle > q.threshold {
                "true"
            } else {
                "false"
            })
            .raw("}");
    }
}
