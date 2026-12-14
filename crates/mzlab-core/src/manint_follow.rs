//! The windows of `manint` applied to the other samples: where a window drawn on one sample lands on the same channel of the others (the apex searched
//! within the window's width on each side, an apex outside moves the window, none leaves it), the items of the table (drawn + applied, grouped by peak)
//! and `follow_text`, the page's `api/manfollow` and `mzlab-cli peak table --set shifts=true`. A followed row also says how much its peak looks like
//! the source's (`Found::shape`), so an interference that keeps the apex in place still shows.

use super::{
    channel_of, key_of, parse, samples_and_keys, Error, Item, Key, Result, Sample, Trace, Value,
    FOLLOW_SN, SN_POINTS, SN_SMOOTH,
};
use crate::peak1d::find_peak;
use crate::peakq_lr::near_idx;

/// The points under which `Found::shape` is left empty (the count is still given).
pub(super) const SHAPE_MIN: usize = 5;

/// What the apex search of a followed window found: the shift (min) against the source's apex and how much the peak looks like the source's:
/// `shape` is the correlation (Pearson r, clipped at 0) of the two traces inside the target window, apexes aligned, so a height or a flat baseline
/// does not count; `points` are the target scans it used (`shape` empty under `SHAPE_MIN`). Evidence only: no threshold.
#[derive(Clone, Copy, Debug)]
pub(super) struct Found {
    pub shift: f64,
    pub shape: Option<f64>,
    pub points: usize,
}

/// The shape similarity of `dst` inside `a..b` (its own window) to `src`, the source apex `sa` moved onto the target apex `ta`: the source is read at
/// `t - (ta - sa)` by linear interpolation; a target scan outside the source trace is not used.
fn shape_of(
    src: &Trace,
    dst: &Trace,
    (a, b): (f64, f64),
    (sa, ta): (f64, f64),
) -> (Option<f64>, usize) {
    let at = |s: f64| -> Option<f64> {
        let j = src.t.partition_point(|&x| x < s);
        if j == 0 || j >= src.t.len() {
            return (j < src.t.len() && src.t[j] == s).then(|| src.y[j]);
        }
        let (t0, t1) = (src.t[j - 1], src.t[j]);
        let w = if t1 > t0 { (s - t0) / (t1 - t0) } else { 0.0 };
        Some(src.y[j - 1] + w * (src.y[j] - src.y[j - 1]))
    };
    let pairs: Vec<(f64, f64)> = (0..dst.t.len())
        .filter(|&i| dst.t[i] >= a && dst.t[i] <= b)
        .filter_map(|i| at(dst.t[i] - (ta - sa)).map(|v| (v, dst.y[i])))
        .collect();
    let n = pairs.len();
    if n < SHAPE_MIN {
        return (None, n);
    }
    let (mx, my) = pairs.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0, m.1 + p.1));
    let (mx, my) = (mx / n as f64, my / n as f64);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (x, y) in &pairs {
        sxy += (x - mx) * (y - my);
        sxx += (x - mx) * (x - mx);
        syy += (y - my) * (y - my);
    }
    let r = sxy / (sxx * syy).sqrt();
    (r.is_finite().then(|| crate::json::round(r.max(0.0), 3)), n)
}

/// The window `a..b` of the channel `src` applied to the same channel `dst` of another sample: the apex is searched within the window's width on each
/// side (`peak1d::find_peak`, S/N ≥ `FOLLOW_SN`); an apex inside the window keeps its edges (`applied`), one outside moves the window by the apex's offset
/// from the source's (`shifted`), none leaves it where it was (`no_peak`). With `max_shift` a move longer than it is refused: the window stays where it was
/// (`too_far`, rigid mode at 0). `off` (min) is what the internal RT reference already explains (target shift - source shift, `manint_rtref`): the
/// search starts from the edges moved by it and the shift found, the one `max_shift` judges, is only the rest. Returns the shift applied (min, `off`
/// included), the shift the search found (the evidence, also of a refused one) with the shape of the peak there, and the origin.
fn follow(
    src: &Trace,
    dst: &Trace,
    (a0, b0): (f64, f64),
    off: f64,
    max_shift: Option<f64>,
) -> (f64, Option<Found>, &'static str) {
    let width = b0 - a0;
    let sa = (near_idx(&src.t, a0)..=near_idx(&src.t, b0))
        .fold(None::<usize>, |m, j| match m {
            Some(k) if src.y[k] >= src.y[j] => Some(k),
            _ => Some(j),
        })
        .map_or((a0 + b0) / 2.0, |k| src.t[k]);
    let at_src = sa + off;
    let (a, b) = (a0 + off, b0 + off);
    // the shape inside the window as it is placed in the target (moved by `shift`), the source apex on the apex found
    let with_shape = |shift: f64, d: f64, apex: f64| {
        let (shape, points) = shape_of(src, dst, (a0 + shift, b0 + shift), (sa, apex));
        Some(Found {
            shift: d,
            shape,
            points,
        })
    };
    let found = find_peak(
        &dst.t,
        &dst.y,
        Some((a + b) / 2.0),
        width / 2.0 + width,
        SN_SMOOTH,
        SN_POINTS,
    )
    .filter(|f| f.ok && f.snr.is_finite() && f.snr >= FOLLOW_SN);
    match found {
        None => (off, None, "no_peak"),
        Some(f) if f.apex_rt >= a && f.apex_rt <= b => (
            off,
            with_shape(off, f.apex_rt - at_src, f.apex_rt),
            "applied",
        ),
        Some(f) => {
            let d = f.apex_rt - at_src;
            match max_shift {
                Some(m) if d.abs() > m => (off, with_shape(off, d, f.apex_rt), "too_far"),
                _ => (off + d, with_shape(off + d, d, f.apex_rt), "shifted"),
            }
        }
    }
}

/// The `max_shift` of a window or of the windows document (min, a number ≥ 0): absent = a window moves as far as its apex is.
fn limit_of(v: &Value) -> Result<Option<f64>> {
    match v.get("max_shift") {
        None | Some(Value::Null) => Ok(None),
        Some(m) => m
            .f64()
            .filter(|m| m.is_finite() && *m >= 0.0)
            .map(Some)
            .ok_or_else(|| Error::new("err.manint.maxShift")),
    }
}

/// The reference shift of every sample (min, by sample) that `manint_rtref::windows_text` writes into a window (`rt_ref_shifts`); none without it.
fn ref_shifts(v: &Value) -> Vec<f64> {
    v.get(crate::manint_rtref::KEY)
        .map_or(&[][..], Value::arr)
        .iter()
        .map(|x| x.f64().filter(|x| x.is_finite()).unwrap_or(0.0))
        .collect()
}

/// The default `max_shift` of the windows document (`{"windows": [...], "max_shift": MIN}`); an array of windows has none.
pub(super) fn max_shift(doc: &Value) -> Result<Option<f64>> {
    limit_of(doc)
}

/// The windows the source `src` (at `at`) gives the other samples that hold its channel and have no window of their own on it (`own`: the samples
/// with one, by channel): one item per sample, in the order of the samples. `refs`: the reference shift of each sample (`ref_shifts`, may be empty).
pub(super) fn followers(
    src: &Item,
    samples: &[Sample],
    own: &[(usize, Key)],
    max_shift: Option<f64>,
    refs: &[f64],
) -> Vec<Item> {
    let tr = &samples[src.file].1[src.tr];
    let k = key_of(tr);
    let mut out = Vec::new();
    for (f, (_, trs, _, _)) in samples.iter().enumerate() {
        let Some(dst) = trs.iter().find(|t| key_of(t) == k) else {
            continue;
        };
        if f == src.file || dst.t.len() < 2 || own.iter().any(|(of, ok)| *of == f && *ok == k) {
            continue;
        }
        let r = |i: usize| refs.get(i).copied().unwrap_or(0.0);
        // `+ 0.0` keeps a zero offset positive, so the bytes without a reference stay the same
        let off = crate::json::round(r(f) - r(src.file), 6) + 0.0;
        let (shift, found, origin) = follow(tr, dst, (src.a, src.b), off, max_shift);
        // a reference offset is rounded as the windows it moved are (`manint_rtref`); without one the edges stay as they always were
        let at = |x: f64| match off {
            0.0 => x + shift,
            _ => crate::json::round(x + shift, 6),
        };
        out.push(Item {
            file: f,
            tr: dst.pos,
            a: at(src.a),
            b: at(src.b),
            shift,
            found,
            origin,
            ..*src
        });
    }
    out
}

/// The other samples' windows for one window of the request (`{"file", "tr", "a", "b"}`) as JSON, `[{"file", "tr", "a", "b", "shift", "origin"}]` in the
/// order of the samples: the edges and the origin `table_text` gives the rows of a window with `follow`, and `found_shift` (min, `null` without a peak):
/// the shift the apex search found, also when `max_shift` (a key of the window) refused it (`too_far`, `shift` 0), `shape` (`null` without a peak or under
/// `SHAPE_MIN` points) and `shape_points` (0 without a peak). A sample with no such channel is left out.
pub fn follow_text(files: &str, window: &str) -> Result<String> {
    let (samples, _) = samples_and_keys(files)?;
    let w = parse(window.as_bytes())?;
    let (file, tr, a, b) = channel_of(&w, &samples)?;
    let src = Item {
        w: 0,
        file,
        tr: tr.pos,
        a,
        b,
        shift: 0.0,
        origin: "manual",
        gkey: a,
        found: None,
    };
    let out: Vec<String> = followers(&src, &samples, &[], limit_of(&w)?, &ref_shifts(&w))
        .iter()
        .map(|f| {
            format!(
                "{{\"file\":{},\"tr\":{},\"a\":{},\"b\":{},\"shift\":{},\"found_shift\":{},\"origin\":\"{}\",\"shape\":{},\"shape_points\":{}}}",
                f.file,
                f.tr,
                f.a,
                f.b,
                f.shift,
                f.found.map_or("null".to_string(), |d| d.shift.to_string()),
                f.origin,
                f.found.and_then(|d| d.shape).map_or("null".to_string(), |v| v.to_string()),
                f.found.map_or(0, |d| d.points)
            )
        })
        .collect();
    Ok(format!("[{}]", out.join(",")))
}

/// The items of the table: the windows drawn (`list`, as `table_text` reads them) and, for those with `follow`, the windows the engine applies to the
/// other samples; a window drawn on another sample over the peak of a source joins that peak's group (it overrides the applied one there).
pub(super) fn items_of(
    list: &Value,
    samples: &[Sample],
    default_max: Option<f64>,
) -> Result<Vec<Item>> {
    let mut items: Vec<Item> = Vec::new();
    for (i, w) in list.arr().iter().enumerate() {
        let (file, tr, a, b) = channel_of(w, samples)?;
        // a window of the automatic mode (`manint_auto`) says its group (`grp`, the mean apex) and whether it has a counterpart in another file
        let origin = match w.get("origin").and_then(Value::str) {
            Some("auto") => "auto",
            Some("unmatched") => "unmatched",
            _ => "manual",
        };
        items.push(Item {
            w: i,
            file,
            tr: tr.pos,
            a,
            b,
            shift: 0.0,
            origin,
            gkey: w.get("grp").and_then(Value::f64).unwrap_or(a),
            found: None,
        });
    }
    // a sample with a window of its own on a channel keeps it: the ones applied from another sample skip that channel there
    let own: Vec<(usize, Key)> = items
        .iter()
        .map(|it| (it.file, key_of(&samples[it.file].1[it.tr])))
        .collect();
    let drawn = items.clone();
    let sources: Vec<&Item> = drawn
        .iter()
        .filter(|it| list.arr()[it.w].get("follow").and_then(Value::bool) == Some(true))
        .collect();
    for it in &sources {
        let w = &list.arr()[it.w];
        let max = limit_of(w)?.or(default_max);
        items.extend(followers(it, samples, &own, max, &ref_shifts(w)));
    }
    // a window drawn in another sample over the peak of a source is a row of that peak's group (it overrides the applied one there)
    for it in items.iter_mut().filter(|it| it.origin == "manual") {
        let k = key_of(&samples[it.file].1[it.tr]);
        let near = |s: &&&Item| {
            let w = s.b - s.a;
            s.file != it.file
                && key_of(&samples[s.file].1[s.tr]) == k
                && it.a <= s.b + w
                && it.b >= s.a - w
        };
        if let Some(s) = sources.iter().find(near) {
            it.gkey = s.gkey;
        }
    }
    Ok(items)
}

#[cfg(test)]
#[path = "manint_shape_tests.rs"]
mod shape_tests;
