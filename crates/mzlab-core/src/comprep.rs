//! What the elemental-composition panel did to a spectrum before asking the engine, now done here from parameters: parabolic centroiding
//! (`cent=max`), the S/N cut (`sn`), the observed M+1/M and M+2/M, the isotope window handed to the score and the minimum-fit filter
//! (`minfit`). The page, the app and the CLI send the raw spectrum (`spec`, `ms2`) and get the same list; the answer says what was applied (`prep`).

use crate::elements::C13_STEP;
use crate::error::{Error, Result};
use crate::routes::Query;

/// Keys that switch the preparation on; none of them present = the query goes to the engine untouched.
const KEYS: [&str; 7] = ["spec", "ms2", "cent", "sn", "minfit", "otol", "isoc"];

type Peaks = (Vec<f64>, Vec<f64>);

/// `mz intensity` per line (or `mz:intensity;...`): pairs with both numbers positive; any separator of space, `;`, `,`, `:` or tab.
fn parse_peaks(text: &str) -> Peaks {
    let (mut mz, mut y) = (Vec::new(), Vec::new());
    for l in text.lines() {
        let mut f = l
            .split(|c: char| c.is_whitespace() || matches!(c, ';' | ',' | ':'))
            .filter(|t| !t.is_empty())
            .map(|t| t.parse::<f64>().unwrap_or(f64::NAN));
        if let (Some(a), Some(b)) = (f.next(), f.next())
            && a > 0.0
            && b > 0.0
        {
            mz.push(a);
            y.push(b);
        }
    }
    (mz, y)
}

/// The vertex of the parabola through the three points of every local maximum of a profile; the end points stay when they are maxima.
pub fn centroid_max(mz: &[f64], y: &[f64]) -> Peaks {
    let (mut om, mut oy, n) = (Vec::new(), Vec::new(), mz.len());
    for i in 0..n {
        let b = y[i];
        let a = if i > 0 { y[i - 1] } else { f64::NAN };
        let c = if i + 1 < n { y[i + 1] } else { f64::NAN };
        if i > 0 && i + 1 < n && b > a && b >= c {
            let den = a - 2.0 * b + c;
            let sh = if den != 0.0 { 0.5 * (a - c) / den } else { 0.0 };
            let step = if sh >= 0.0 {
                mz[i + 1] - mz[i]
            } else {
                mz[i] - mz[i - 1]
            };
            om.push(mz[i] + sh * step);
            oy.push(b - 0.25 * (a - c) * sh);
        } else if (i == 0 || i + 1 == n) && b > 0.0 && (if i == 0 { b >= c } else { b > a }) {
            om.push(mz[i]);
            oy.push(b);
        }
    }
    (om, oy)
}

/// The median of the positive intensities: the noise level of a spectrum.
fn noise(y: &[f64]) -> Option<f64> {
    let mut s: Vec<f64> = y.iter().copied().filter(|v| *v > 0.0).collect();
    Some(crate::signal::median_or_in(&mut s, f64::NAN)).filter(|v| !v.is_nan())
}

/// `x` rounded to `n` decimals (what `toFixed(n)` shows), as the double that prints with those decimals only.
fn fixed(x: f64, n: i32) -> f64 {
    let k = libm::pow(10.0, n as f64);
    libm::round(x * k) / k
}

/// `x` rounded to 6 significant digits (`toPrecision(6)`).
fn sig6(x: f64) -> f64 {
    let e = libm::floor(libm::log10(x)) as i32;
    let k = libm::pow(10.0, (5 - e).abs() as f64);
    if e > 5 {
        libm::round(x / k) * k
    } else {
        libm::round(x * k) / k
    }
}

/// Peaks under `sn` times the noise are dropped; returns the peaks and the noise level (None when `sn` is 0 or nothing is positive).
fn sn_keep(p: Peaks, sn: f64) -> (Peaks, Option<f64>) {
    let Some(nz) = noise(&p.1).filter(|_| sn > 0.0) else {
        return (p, None);
    };
    let lim = sn * nz;
    let (mut mz, mut y) = (Vec::new(), Vec::new());
    for (m, v) in p.0.iter().zip(&p.1) {
        if *v >= lim {
            mz.push(*m);
            y.push(*v);
        }
    }
    ((mz, y), Some(nz))
}

/// M+1/M and M+2/M: the strongest peak within `tol` Da of `mz + k * 13C step`, over the one at `mz`; None when a peak is missing.
fn observed(p: &Peaks, mz: f64, tol: f64) -> (Option<f64>, Option<f64>) {
    let at = |t: f64| {
        p.0.iter()
            .zip(&p.1)
            .filter(|(m, _)| (**m - t).abs() <= tol)
            .fold(0.0_f64, |b, (_, v)| b.max(*v))
    };
    let i0 = at(mz);
    if i0 == 0.0 {
        return (None, None);
    }
    let r = |k: f64| Some(at(mz + k * C13_STEP) / i0).filter(|v| *v > 0.0);
    (r(1.0), r(2.0))
}

fn num(v: Option<f64>) -> String {
    v.map_or("null".into(), |x| x.to_string())
}

fn number(q: &Query, k: &str, d: f64) -> Result<f64> {
    q.some(k).map_or(Ok(d), |s| {
        s.trim().parse().map_err(|_| Error::new("err.comp.query"))
    })
}

/// What the preparation of the main spectrum did, for `prep`.
#[derive(Default)]
struct Spec {
    n_raw: usize,
    n_cent: usize,
    n_kept: usize,
    n_obs: usize,
    level: Option<f64>,
    m12: (Option<f64>, Option<f64>),
}

/// Centroid, cut and read the raw spectrum; the isotope window becomes `obs` of the engine query.
fn prepare_spec(
    raw: Peaks,
    (max, sn, otol): (bool, f64, f64),
    mz: Option<f64>,
    pairs: &mut Vec<(String, String)>,
) -> Spec {
    let mut r = Spec {
        n_raw: raw.0.len(),
        ..Spec::default()
    };
    let c = if max {
        centroid_max(&raw.0, &raw.1)
    } else {
        raw
    };
    r.n_cent = c.0.len();
    let (p, nz) = sn_keep(c, sn);
    (r.n_kept, r.level) = (p.0.len(), nz);
    if let Some(m) = mz {
        let win: Vec<String> =
            p.0.iter()
                .zip(&p.1)
                .filter(|(x, v)| **x >= m - 0.5 && **x <= m + 6.5 && **v > 0.0)
                .map(|(x, v)| format!("{}:{}", fixed(*x, 5), sig6(*v)))
                .collect();
        r.n_obs = win.len();
        pairs.retain(|(k, _)| k != "obs");
        pairs.push(("obs".into(), win.join(";")));
        r.m12 = observed(&p, m, otol);
    }
    r
}

/// The MS2 text cut at `sn`; what is left becomes `frags`. Returns the counts before and after and the noise.
fn prepare_ms2(
    q: &Query,
    sn: f64,
    pairs: &mut Vec<(String, String)>,
) -> (usize, usize, Option<f64>) {
    let raw = q.some("ms2").map(parse_peaks);
    let n_ms2 = raw.as_ref().map_or(0, |p| p.0.len());
    let ms2 = raw.map(|p| sn_keep(p, sn));
    let (kept, noise) = ms2.as_ref().map_or((0, None), |(p, nz)| (p.0.len(), *nz));
    if let Some((p, _)) = ms2.filter(|(p, _)| !p.0.is_empty()) {
        pairs.retain(|(k, _)| k != "frags");
        let t: Vec<String> =
            p.0.iter()
                .zip(&p.1)
                .map(|(m, v)| format!("{m}:{v}"))
                .collect();
        pairs.push(("frags".into(), t.join(";")));
    }
    (n_ms2, kept, noise)
}

/// The composition route with the spectrum prepared: `engine` answers on a query that carries `obs`, `frags`, `m1`, `m2` ready.
pub fn route(q: &Query, engine: fn(&Query) -> Result<String>) -> Result<String> {
    if !KEYS.iter().any(|k| q.some(k).is_some()) {
        return engine(q);
    }
    let bad = || Error::new("err.comp.query");
    let cent = q.some("cent").unwrap_or("file");
    if !matches!(cent, "file" | "max") {
        return Err(bad());
    }
    let (sn, minfit, otol) = (
        number(q, "sn", 0.0)?,
        number(q, "minfit", 0.0)?,
        number(q, "otol", 0.006)?,
    );
    let mz: Option<f64> = q.get("mz").and_then(|s| s.trim().parse().ok());
    let mut pairs: Vec<(String, String)> =
        q.0.iter()
            .filter(|(k, _)| !KEYS.contains(&k.as_str()))
            .cloned()
            .collect();
    let spec = q.some("spec").map(parse_peaks).filter(|p| !p.0.is_empty());
    let sp = spec.map_or_else(Spec::default, |raw| {
        prepare_spec(raw, (cent == "max", sn, otol), mz, &mut pairs)
    });
    let (n_raw, n_cent, n_kept, n_obs, level, m12) =
        (sp.n_raw, sp.n_cent, sp.n_kept, sp.n_obs, sp.level, sp.m12);
    let (n_ms2, n_ms2_kept, ms2_noise) = prepare_ms2(q, sn, &mut pairs);
    let iso_check = q.some("isoc").is_some_and(|v| v != "0");
    if iso_check {
        for (k, v) in [("m1", m12.0), ("m2", m12.1)] {
            if let (None, Some(x)) = (q.some(k), v) {
                pairs.retain(|(n, _)| n != k);
                pairs.push((k.into(), x.to_string()));
            }
        }
    }
    let out = engine(&Query(pairs))?;
    let (head, rows) = split_results(&out);
    let total = rows.len();
    let kept: Vec<&str> = rows
        .into_iter()
        .filter(|r| minfit <= 0.0 || fit_ok(r, minfit))
        .collect();
    let dropped = total - kept.len();
    let prep = format!(
        ",\"prep\":{{\"cent\":\"{cent}\",\"sn\":{sn},\"noise\":{},\"minfit\":{minfit},\"otol\":{otol},\"c13_step\":{C13_STEP},\"n_raw\":{n_raw},\"n_centroid\":{n_cent},\"n_kept\":{n_kept},\"n_obs\":{n_obs},\"m1\":{},\"m2\":{},\"iso_check\":{iso_check},\"n_ms2\":{n_ms2},\"n_ms2_kept\":{n_ms2_kept},\"ms2_noise\":{},\"n_dropped_minfit\":{dropped}}}",
        num(level), num(m12.0), num(m12.1), num(ms2_noise)
    );
    Ok(format!("{head},\"results\":[{}]{prep}}}", kept.join(",")))
}

/// The answer cut at its result list: the text before `,"results":[` and the result objects as they were written.
fn split_results(out: &str) -> (&str, Vec<&str>) {
    let Some(i) = out.find(",\"results\":[") else {
        return (out.strip_suffix('}').unwrap_or(out), vec![]);
    };
    let body = &out[i + 12..out.len() - 2];
    let (mut rows, mut depth, mut start, mut in_str, mut esc) = (Vec::new(), 0, 0, false, false);
    for (k, c) in body.char_indices() {
        match (in_str, c) {
            (true, _) if esc => esc = false,
            (true, '\\') => esc = true,
            (true, '"') => in_str = false,
            (true, _) => {}
            (false, '"') => in_str = true,
            (false, '{' | '[') => depth += 1,
            (false, '}' | ']') => {
                depth -= 1;
                if depth == 0 {
                    rows.push(&body[start..=k]);
                    start = k + 2;
                }
            }
            _ => {}
        }
    }
    (&out[..i], rows)
}

/// A candidate stays when it has no score, or its combined score in percent reaches `minfit`.
fn fit_ok(row: &str, minfit: f64) -> bool {
    let Some(i) = row.find(",\"score\":{\"mass\":") else {
        return true;
    };
    let t = &row[i..];
    let Some(j) = t.find("\"total\":") else {
        return true;
    };
    let v = &t[j + 8..];
    v[..v.find('}').unwrap_or(v.len())]
        .parse::<f64>()
        .map_or(true, |x| x * 100.0 >= minfit)
}
