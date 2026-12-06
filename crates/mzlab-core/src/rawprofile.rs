//! `raw profile` (`raw-profile/1`, `docs/agenti/raw-profile.md`): how one mass changes with time in each series. It reads the `raw xic` rows of the
//! files (never measures again), orders them by the `samples/1` time of each file and names the shape of each series (absent, sporadic, flat,
//! rise, decay, rise_fall, irregular) with the numbers and thresholds that decided it (`shape_rule`). The CLI, the app (op `rawprofile`) and
//! the lazy `.wasm` `rawprofile` all call `profile`, so their bytes are one.

use crate::error::{Error, Result};
use crate::json::{parse, round, Out, Value};
use crate::routes::Query;
use crate::samples::Sample;

pub const SCHEMA: &str = "raw-profile/1";

/// The thresholds of the shape classes (`--set`, route keys of the same names).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// |Spearman rho| of a rise or a decay.
    pub rho_min: f64,
    /// The end value of a rise (the first of a decay) within this share of the maximum.
    pub end_frac: f64,
    /// Both ends of a rise_fall under this share of the maximum.
    pub inner_frac: f64,
    /// max / min over a series with a peak at every point.
    pub flat_ratio: f64,
}

impl Default for Shape {
    fn default() -> Self {
        Shape {
            rho_min: 0.8,
            end_frac: 0.2,
            inner_frac: 0.5,
            flat_ratio: 1.5,
        }
    }
}

/// The question: the quantity of the rows that is profiled and the shape thresholds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ask {
    /// `area` (true) or `height`.
    pub area: bool,
    pub s: Shape,
    /// `figure=1`: the route answers the SVG of `rawprofile_fig` instead of the JSON.
    pub figure: bool,
}

fn bad(name: &str, value: &str) -> Error {
    Error::new("err.raw.profile.param")
        .with("name", name)
        .with("value", value)
}

impl Ask {
    /// `[quantity=area|height][&rho_min=..&end_frac=..&inner_frac=..&flat_ratio=..][&figure=1]`; a value out of its range is refused.
    pub fn of(q: &Query) -> Result<Ask> {
        let d = Shape::default();
        let num = |k: &str, d: f64, ok: fn(f64) -> bool| match q.some(k) {
            None => Ok(d),
            Some(v) => v
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && ok(*x))
                .ok_or_else(|| bad(k, v)),
        };
        let area = match q.some("quantity") {
            None | Some("area") => true,
            Some("height") => false,
            Some(v) => return Err(bad("quantity", v)),
        };
        let figure = match q.some("figure") {
            None => false,
            Some("1") => true,
            Some(v) => return Err(bad("figure", v)),
        };
        Ok(Ask {
            area,
            s: Shape {
                rho_min: num("rho_min", d.rho_min, |x| x > 0.0 && x <= 1.0)?,
                end_frac: num("end_frac", d.end_frac, |x| (0.0..1.0).contains(&x))?,
                inner_frac: num("inner_frac", d.inner_frac, |x| x > 0.0 && x < 1.0)?,
                flat_ratio: num("flat_ratio", d.flat_ratio, |x| x >= 1.0)?,
            },
            figure,
        })
    }

    /// The thresholds as JSON (`shape_set`, and `provenance.params` of the CLI).
    pub fn json(&self) -> String {
        let mut o = Out::default();
        o.raw("{\"rho_min\":")
            .num(self.s.rho_min)
            .raw(",\"end_frac\":")
            .num(self.s.end_frac);
        o.raw(",\"inner_frac\":")
            .num(self.s.inner_frac)
            .raw(",\"flat_ratio\":")
            .num(self.s.flat_ratio)
            .raw("}");
        o.0
    }
}

/// One file's `raw xic` answer: its name, the members of its sample (`scan_time_s`, `ion_quantum`) and its row of the mass.
pub struct In<'a> {
    pub file: &'a str,
    pub members: &'a Value,
    pub row: &'a Value,
}

/// The profile: the members `quantity`, `shape_set`, `rows`, `series` (no braces) and the warnings, each a JSON object.
pub struct Done {
    pub body: String,
    pub warnings: Vec<String>,
}

/// A point of a series: the input index, the sample and the row.
struct Point<'a> {
    i: usize,
    s: &'a Sample,
}

/// The series of a sample: blanks, washes, darks and the other roles are their own series (`role`), samples and time zeros keep `series`.
fn group_of(s: &Sample) -> (&str, &str) {
    let role = match s.role() {
        "t0" | "sample" => "sample",
        "blank" if s.blank_kind.as_deref() == Some("wash") => "wash",
        r => r,
    };
    (role, s.series.as_str())
}

/// The sample of `file`: the same name, or the same last path part.
fn sample_of<'a>(samples: &'a [Sample], file: &str) -> Option<&'a Sample> {
    let base = |p: &str| p.rsplit(['/', '\\']).next().unwrap_or(p).to_string();
    samples
        .iter()
        .find(|s| s.file == file)
        .or_else(|| samples.iter().find(|s| base(&s.file) == base(file)))
}

fn warn(key: &str, file: &str) -> String {
    let mut o = Out::default();
    o.raw("{\"key\":")
        .str(key)
        .raw(",\"params\":{\"file\":")
        .str(file)
        .raw("}}");
    o.0
}

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(|x| x.f64())
}

/// Average ranks (ties share their mean rank), 1-based.
fn ranks(y: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..y.len()).collect();
    crate::sortc::slice_by(&mut idx, |a, b| y[*a].total_cmp(&y[*b]));
    let mut r = vec![0.0; y.len()];
    let mut k = 0;
    while k < idx.len() {
        let mut e = k;
        while e + 1 < idx.len() && y[idx[e + 1]] == y[idx[k]] {
            e += 1;
        }
        let mean = (k + e) as f64 / 2.0 + 1.0;
        for &j in &idx[k..=e] {
            r[j] = mean;
        }
        k = e + 1;
    }
    r
}

/// Spearman's rho of `y` against its order (Pearson on average ranks); None under 3 points or with every value equal.
pub fn spearman(y: &[f64]) -> Option<f64> {
    let n = y.len();
    if n < 3 {
        return None;
    }
    let (a, b) = ((1..=n).map(|i| i as f64).collect::<Vec<_>>(), ranks(y));
    let m = (n as f64 + 1.0) / 2.0;
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (da, db) = (a[i] - m, b[i] - m);
        sab += da * db;
        saa += da * da;
        sbb += db * db;
    }
    (sbb > 0.0).then(|| sab / (saa * sbb).sqrt())
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    crate::sortc::slice_by(&mut v, f64::total_cmp);
    let n = v.len();
    (n > 0).then(|| {
        if n % 2 == 1 {
            v[n / 2]
        } else {
            (v[n / 2 - 1] + v[n / 2]) / 2.0
        }
    })
}

/// The class of one series from its values `y` (0 for a point that is not a `peak`) and which points are `peak`, with the evidence and the rule.
pub struct Class {
    pub shape: &'static str,
    pub rule: String,
    pub rho: Option<f64>,
    pub max: Option<f64>,
    pub max_at: Option<usize>,
    pub first_frac: Option<f64>,
    pub last_frac: Option<f64>,
    pub max_min_ratio: Option<f64>,
    pub fold_per_step: Option<f64>,
}

fn r4(x: f64) -> f64 {
    round(x, 4)
}

/// The evidence of a series with at least one peak: max, its point, the ends as shares of it and max/min over the peaks.
fn evidence(y: &[f64], peak: &[bool], c: &mut Class) {
    let n = y.len();
    let mx = y.iter().copied().fold(f64::MIN, f64::max);
    let mn = (0..n)
        .filter(|&i| peak[i])
        .map(|i| y[i])
        .fold(f64::MAX, f64::min);
    c.max = Some(mx);
    c.max_at = y.iter().position(|v| *v == mx);
    if mx > 0.0 {
        c.first_frac = Some(r4(y[0] / mx));
        c.last_frac = Some(r4(y[n - 1] / mx));
    }
    c.max_min_ratio = (mn > 0.0).then(|| r4(mx / mn));
}

/// The text of a number that may be missing.
fn or_na(v: Option<f64>) -> String {
    v.map_or("n/a".to_string(), |r| r.to_string())
}

pub fn classify(y: &[f64], peak: &[bool], s: &Shape) -> Class {
    let (n, k) = (y.len(), peak.iter().filter(|p| **p).count());
    let mut c = Class {
        shape: "absent",
        rule: String::new(),
        rho: spearman(y).map(r4),
        max: None,
        max_at: None,
        first_frac: None,
        last_frac: None,
        max_min_ratio: None,
        fold_per_step: None,
    };
    let head = format!("peak at {k} of {n} points");
    if k == 0 {
        c.rule = format!("{head} -> absent");
        return c;
    }
    evidence(y, peak, &mut c);
    if 2 * k < n && !(1..n).any(|i| peak[i] && peak[i - 1]) {
        c.shape = "sporadic";
        c.rule = format!("{head} (fewer than half), none next to another -> sporadic");
        return c;
    }
    let (first, last) = (c.first_frac.unwrap_or(0.0), c.last_frac.unwrap_or(0.0));
    let (end, at, rho) = (r4(1.0 - s.end_frac), c.max_at.unwrap_or(0), or_na(c.rho));
    let ratio = c.max_min_ratio.unwrap_or(f64::INFINITY);
    (c.shape, c.rule) = if k == n && ratio <= s.flat_ratio {
        (
            "flat",
            format!(
                "{head}; max/min {ratio} <= flat_ratio {} -> flat",
                s.flat_ratio
            ),
        )
    } else if c.rho.is_some_and(|r| r >= s.rho_min) && last >= end {
        (
            "rise",
            format!(
                "{head}; rho {rho} >= rho_min {}; last {last} of max >= 1 - end_frac {end} -> rise",
                s.rho_min
            ),
        )
    } else if c.rho.is_some_and(|r| r <= -s.rho_min) && first >= end {
        let folds = (1..n)
            .filter(|&i| y[i] > 0.0 && y[i - 1] > 0.0)
            .map(|i| y[i - 1] / y[i])
            .collect();
        c.fold_per_step = median(folds).map(r4);
        ("decay", format!("{head}; rho {rho} <= -rho_min -{}; first {first} of max >= 1 - end_frac {end} -> decay", s.rho_min))
    } else if at > 0 && at + 1 < n && first < s.inner_frac && last < s.inner_frac {
        ("rise_fall", format!("{head}; max at inner point {}; first {first} and last {last} of max < inner_frac {} -> rise_fall", at + 1, s.inner_frac))
    } else {
        ("irregular", format!(
            "{head}; max/min {} (flat needs a peak at every point and <= {}); rho {rho} (rise and decay need |rho| >= {} with the end at >= {end} of max: first {first}, last {last}); max at point {} (rise_fall needs it inner with both ends < {}) -> irregular",
            or_na(c.max_min_ratio), s.flat_ratio, s.rho_min, at + 1, s.inner_frac
        ))
    };
    c
}

/// One row of a series: where the file sits, its verdict and value, the counting sigma and the upper limit (area only).
fn row_json(x: &In, s: &Sample, (role, name): (&str, &str), ask: &Ask) -> (String, f64, bool) {
    let (row, m) = (x.row, x.members);
    let qk = if ask.area { "area" } else { "height" };
    let verdict = row
        .get("verdict")
        .and_then(|v| v.str())
        .unwrap_or("no_data");
    let value = num(row, qk);
    let q = m.get("ion_quantum").and_then(|v| num(v, "cps"));
    let sigma = num(row, "counts_sigma")
        .zip(q)
        .zip(num(m, "scan_time_s"))
        .filter(|_| ask.area)
        .map(|((c, q), dt)| round(c * q * dt, 3));
    let ul = num(row, "ul_area").filter(|_| ask.area && verdict == "nothing");
    let mut o = Out::default();
    o.raw("{\"series\":").str(name).raw(",\"role\":").str(role);
    o.raw(",\"time\":")
        .opt(s.time_min)
        .raw(",\"order\":")
        .int(i64::from(s.order));
    o.raw(",\"file\":")
        .str(x.file)
        .raw(",\"verdict\":")
        .str(verdict);
    o.raw(",\"value\":")
        .opt(value)
        .raw(",\"sigma\":")
        .opt(sigma);
    o.raw(",\"ul\":")
        .opt(ul)
        .raw(",\"ul_alpha\":")
        .opt(ul.and(num(row, "ul_alpha")));
    o.raw("}");
    let peak = verdict == "peak";
    (o.0, if peak { value.unwrap_or(0.0) } else { 0.0 }, peak)
}

/// The rows of one series in time order and its summary with the class.
fn series_json(
    ins: &[In],
    g: (&str, &str),
    mut v: Vec<Point>,
    ask: &Ask,
    rows: &mut Vec<String>,
) -> String {
    let timed = v.iter().all(|p| p.s.time_min.is_some());
    let x_of = |p: &Point| {
        if timed {
            p.s.time_min.unwrap_or(0.0)
        } else {
            f64::from(p.s.order)
        }
    };
    crate::sortc::slice_by(&mut v, |a, b| {
        x_of(a).total_cmp(&x_of(b)).then(a.i.cmp(&b.i))
    });
    let (mut y, mut peak, mut xs) = (Vec::new(), Vec::new(), Vec::new());
    for p in &v {
        let (r, value, is_peak) = row_json(&ins[p.i], p.s, g, ask);
        rows.push(r);
        y.push(value);
        peak.push(is_peak);
        xs.push(x_of(p));
    }
    let c = classify(&y, &peak, &ask.s);
    let mut o = Out::default();
    o.raw("{\"series\":").str(g.1).raw(",\"role\":").str(g.0);
    o.raw(",\"x\":")
        .str(if timed { "time_min" } else { "injection_order" });
    o.raw(",\"n\":")
        .int(y.len() as i64)
        .raw(",\"n_peak\":")
        .int(peak.iter().filter(|p| **p).count() as i64);
    o.raw(",\"x_values\":")
        .floats(&xs)
        .raw(",\"shape\":")
        .str(c.shape)
        .raw(",\"shape_rule\":")
        .str(&c.rule);
    o.raw(",\"rho\":").opt(c.rho).raw(",\"max\":").opt(c.max);
    o.raw(",\"max_at\":").opt(c.max_at.map(|i| xs[i]));
    o.raw(",\"first_frac\":")
        .opt(c.first_frac)
        .raw(",\"last_frac\":")
        .opt(c.last_frac);
    o.raw(",\"max_min_ratio\":")
        .opt(c.max_min_ratio)
        .raw(",\"fold_per_step\":")
        .opt(c.fold_per_step);
    o.raw("}");
    o.0
}

/// The profile of the answers `ins` (file order) with the roles, series and times of `samples`.
pub fn profile(ins: &[In], samples: &[Sample], ask: &Ask) -> Done {
    let mut warnings = Vec::new();
    // series in the order of their first file
    let mut groups: Vec<((&str, &str), Vec<Point>)> = Vec::new();
    for (i, x) in ins.iter().enumerate() {
        let Some(s) = sample_of(samples, x.file) else {
            warnings.push(warn("warn.raw.profile.notInSamples", x.file));
            continue;
        };
        let g = group_of(s);
        match groups.iter_mut().find(|(k, _)| *k == g) {
            Some((_, v)) => v.push(Point { i, s }),
            None => groups.push((g, vec![Point { i, s }])),
        }
    }
    let (mut rows, mut series) = (Vec::new(), Vec::new());
    for (g, v) in groups {
        series.push(series_json(ins, g, v, ask, &mut rows));
    }
    let mut o = Out::default();
    o.raw("\"quantity\":")
        .str(if ask.area { "area" } else { "height" });
    o.raw(",\"shape_set\":").raw(&ask.json());
    o.raw(",\"rows\":[")
        .raw(&rows.join(","))
        .raw("],\"series\":[")
        .raw(&series.join(","))
        .raw("]");
    Done {
        body: o.0,
        warnings,
    }
}

/// The site and app entry: `answers` = `[{"file", "answer"}]` with each `answer` the `/api/rawxic` text of one sample (one mass), `samples` a
/// `samples/1` text, `query` the `Ask` keys; the `raw-profile/1` document without the CLI's `query`, `files` and `provenance`. `figure=1` is checked
/// here and drawn by `route_text` (app) or by `figure_text` in the `.wasm` `rawiso` (site), so the `.wasm` `rawprofile` links no drawing code.
pub fn route_json(answers: &str, samples: &str, query: &str) -> Result<String> {
    let ask = Ask::of(&Query::parse(query))?;
    let cs = crate::samples::from_json(samples.as_bytes())?;
    let doc = parse(answers.as_bytes()).map_err(|_| bad("answers", "not JSON"))?;
    let mut ins = Vec::new();
    for a in doc.arr() {
        let file = a
            .get("file")
            .and_then(|f| f.str())
            .ok_or_else(|| bad("answers", "an entry without file"))?;
        let ans = a.get("answer").ok_or_else(|| bad("answers", file))?;
        match ans.get("rows").map(|r| r.arr()) {
            Some([row]) => ins.push(In {
                file,
                members: ans,
                row,
            }),
            _ => return Err(Error::new("err.raw.profile.oneMass").with("file", file)),
        }
    }
    let d = profile(&ins, &cs, &ask);
    Ok(format!(
        "{{\"schema\":\"{SCHEMA}\",{},\"warnings\":[{}]}}",
        d.body,
        d.warnings.join(",")
    ))
}

/// The app entry (op `rawprofile`): `route_json`, and with `figure=1` the SVG of its document instead.
pub fn route_text(answers: &str, samples: &str, query: &str) -> Result<String> {
    let doc = route_json(answers, samples, query)?;
    if Ask::of(&Query::parse(query))?.figure {
        return crate::rawprofile_fig::figure_text(&doc);
    }
    Ok(doc)
}

#[cfg(test)]
#[path = "rawprofile_tests.rs"]
mod tests;
