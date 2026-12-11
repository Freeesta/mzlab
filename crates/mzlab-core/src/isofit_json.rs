//! The request and the answer of `isofit` as JSON text. Request: `{"formula","adduct","mz":[..],"y":[..]}` (or `"points":[[mz,y],..]`, the
//! `spectrum/1` of `spectrum get`), `"mode":"unit"|"hr"` and the parameters of `PARAMS` (any may be missing; an unknown member is refused).
//! Answer `iso-fit/1` (`docs/schemi/iso-fit-1.json`): every stick with the observed peak it took and the differences, the peaks no stick explains,
//! the scale, the window to zoom on, the score, every parameter with where its value came from, and the warnings.

use crate::error::{Error, Result};
use crate::isofit::{fit, Fit, How, Params, Width};
use crate::json::{parse, round, Out, Value};

/// The numeric parameters a request (and `--set` of the CLI) may carry, with what they are.
pub const PARAMS: [&str; 10] = [
    "min_rel",
    "tol_da",
    "tol_ppm",
    "margin",
    "sigma_da",
    "sigma_ppm",
    "sigma_int",
    "r200",
    "width_da",
    "width_ppm",
];
const TEXTS: [&str; 5] = ["formula", "adduct", "mode", "kind", "scale"];
/// The members that are neither the ion nor a parameter: the points, and how the answer is written.
const OTHER: [&str; 5] = ["mz", "y", "points", "format", "label"];
const NO_MONO: &str = "warn.iso.fit.noMono";
const FEW: &str = "warn.iso.fit.fewSticks";

fn value(name: &'static str) -> Error {
    Error::new("err.iso.fit.value").with("name", name)
}

fn input(what: &'static str) -> Error {
    Error::new("err.iso.fit.input").with("what", what)
}

fn nums(v: &Value, key: &'static str) -> Result<Vec<f64>> {
    let a = v.get(key).ok_or_else(|| input(key))?;
    a.arr()
        .iter()
        .map(|x| x.f64().ok_or_else(|| input(key)))
        .collect()
}

/// The points of the request: `mz` and `y` of the same length, or `points`.
pub(crate) fn points(v: &Value) -> Result<(Vec<f64>, Vec<f64>)> {
    if let Some(p) = v.get("points") {
        let pair = |x: &Value| {
            x.at(0)
                .and_then(Value::f64)
                .zip(x.at(1).and_then(Value::f64))
        };
        let all: Option<Vec<(f64, f64)>> = p.arr().iter().map(pair).collect();
        return all
            .map(|a| a.into_iter().unzip())
            .ok_or_else(|| input("points"));
    }
    let (mz, y) = (nums(v, "mz")?, nums(v, "y")?);
    if mz.len() != y.len() {
        return Err(input("y"));
    }
    Ok((mz, y))
}

/// What a request asks: the points, the ion, the parameters and the names of the ones it gave.
pub struct Request {
    pub mz: Vec<f64>,
    pub y: Vec<f64>,
    pub formula: String,
    pub adduct: String,
    pub params: Params,
    pub given: Vec<&'static str>,
    /// `"format":"csv"`: the answer is the table of `isofit_csv` instead of `iso-fit/1`.
    pub csv: bool,
    /// `"label"`: how the caller names the spectrum (file, scan or time range), written in the table.
    pub label: String,
}

/// A text member of the request, none when it is absent. Out of line: `read` asks for seven of them.
#[inline(never)]
fn text_member<'a>(v: &'a Value, k: &'static str) -> Result<Option<&'a str>> {
    match v.get(k) {
        None => Ok(None),
        Some(x) => x.str().map(Some).ok_or_else(|| value(k)),
    }
}

/// The numeric members of a request into `p`; `given` gains the name of each one present.
fn numbers(v: &Value, hr: bool, p: &mut Params, given: &mut Vec<&'static str>) -> Result<()> {
    // by place in PARAMS (comparing the names again would be ten string comparisons in the `.wasm`): 7 is r200, 7-9 are the widths
    let mut widths = 0;
    for (i, name) in PARAMS.into_iter().enumerate() {
        let Some(x) = v.get(name) else { continue };
        // the resolving power may be 0 (the whole fine structure); every other value is above zero
        let n = x
            .f64()
            .filter(|n| n.is_finite() && (*n > 0.0 || (i == 7 && *n == 0.0)));
        let n = n.ok_or_else(|| value(name))?;
        given.push(name);
        widths += usize::from(i >= 7);
        match i {
            0 => p.min_rel = n,
            1 => p.tol_da = n,
            2 => p.tol_ppm = n,
            3 => p.margin = n,
            4 => p.sigma_da = n,
            5 => p.sigma_ppm = n,
            6 => p.sigma_int = n,
            7 if n > 0.0 => p.width = Width::R200(n),
            7 => p.width = Width::None,
            8 => p.width = Width::Da(n),
            _ => p.width = Width::Ppm(n),
        }
    }
    if widths > 1 {
        return Err(value("width_da"));
    }
    if !hr && widths > 0 {
        return Err(value("mode"));
    }
    if p.min_rel > 100.0 {
        return Err(value("min_rel"));
    }
    Ok(())
}

pub fn read(text: &str) -> Result<Request> {
    let v = parse(text.as_bytes()).map_err(|_| input("request"))?;
    let known = |k: &str| PARAMS.contains(&k) || TEXTS.contains(&k) || OTHER.contains(&k);
    if let Some((k, _)) = v.entries().iter().find(|(k, _)| !known(k)) {
        return Err(Error::new("err.iso.fit.param").with("name", k));
    }
    let text_of = |k: &'static str| text_member(&v, k);
    let ion = |k: &'static str| Error::new("err.iso.fit.ion").with("what", k);
    let formula = text_of("formula")?.ok_or_else(|| ion("formula"))?;
    let adduct = text_of("adduct")?.ok_or_else(|| ion("adduct"))?;
    let mut given = Vec::new();
    let hr = match text_of("mode")? {
        None | Some("unit") => false,
        Some("hr") => true,
        Some(_) => return Err(value("mode")),
    };
    let csv = match text_of("format")? {
        None | Some("json") => false,
        Some("csv") => true,
        Some(_) => return Err(value("format")),
    };
    let label = text_of("label")?.unwrap_or_default().to_string();
    let mut p = Params::defaults(hr);
    match text_of("kind")? {
        None | Some("auto") => {}
        Some("profile") => p.profile = Some(true),
        Some("centroid") => p.profile = Some(false),
        Some(_) => return Err(value("kind")),
    }
    match text_of("scale")? {
        None | Some("fit") => {}
        Some("mono") => p.scale_mono = true,
        Some(_) => return Err(value("scale")),
    }
    for k in TEXTS.iter().skip(2).filter(|k| v.get(k).is_some()) {
        given.push(*k);
    }
    numbers(&v, hr, &mut p, &mut given)?;
    let (mz, y) = points(&v)?;
    Ok(Request {
        mz,
        y,
        formula: formula.to_string(),
        adduct: adduct.to_string(),
        params: p,
        given,
        csv,
        label,
    })
}

fn params_json(o: &mut Out, p: &Params, given: &[&str]) {
    let src = |k: &str| {
        if given.contains(&k) {
            "given"
        } else {
            "default"
        }
    };
    let mut first = true;
    let mut row = |o: &mut Out, name: &str, source: &str| {
        o.raw(if first { "{\"name\":" } else { ",{\"name\":" })
            .str(name);
        o.raw(",\"source\":").str(source).raw(",\"value\":");
        first = false;
    };
    row(o, "mode", src("mode"));
    o.str(if p.hr { "hr" } else { "unit" }).raw("}");
    row(o, "scale", src("scale"));
    o.str(if p.scale_mono { "mono" } else { "fit" }).raw("}");
    let unit = ["tol_da", "sigma_da"];
    let high = ["tol_ppm", "sigma_ppm"];
    for (name, v) in [
        ("min_rel", p.min_rel),
        ("tol_da", p.tol_da),
        ("tol_ppm", p.tol_ppm),
        ("margin", p.margin),
        ("sigma_da", p.sigma_da),
        ("sigma_ppm", p.sigma_ppm),
        ("sigma_int", p.sigma_int),
    ] {
        // only the parameters of the mode asked: the others played no part
        if (p.hr && unit.contains(&name)) || (!p.hr && high.contains(&name)) {
            continue;
        }
        row(o, name, src(name));
        kn(o, "", Some(v), RAW);
        o.raw("}");
    }
    if p.hr {
        let (name, v) = match p.width {
            Width::None | Width::R200(_) => {
                ("r200", if let Width::R200(r) = p.width { r } else { 0.0 })
            }
            Width::Da(v) => ("width_da", v),
            Width::Ppm(v) => ("width_ppm", v),
        };
        row(o, name, src(name));
        kn(o, "", Some(v), RAW);
        o.raw("}");
    }
}

/// The sticks of the answer: theoretical, observed and their differences (null where no peak was paired).
/// "As it is" for `kn`: no rounding.
const RAW: usize = usize::MAX;

/// `key` (raw text, with its comma and colon), then a number rounded to `dec` decimals or `null`. Out of line on purpose, like
/// `ks` and `ki`: the answer writes some forty values and one copy of each formatting keeps the site's library `.wasm` small.
#[inline(never)]
fn kn(o: &mut Out, key: &str, v: Option<f64>, dec: usize) {
    o.raw(key);
    match v {
        Some(x) => o.num(if dec == RAW { x } else { round(x, dec) }),
        None => o.raw("null"),
    };
}

#[inline(never)]
fn ks(o: &mut Out, key: &str, v: &str) {
    o.raw(key).str(v);
}

#[inline(never)]
fn ki(o: &mut Out, key: &str, v: i64) {
    o.raw(key).int(v);
}

/// The name of the scale used.
pub(crate) fn how_text(f: &Fit) -> &'static str {
    match f.how {
        How::Fit => "fit",
        How::Mono => "mono",
        How::WindowTop => "window_top",
    }
}

/// The sticks found and the means of the mass and intensity terms over them (none when no stick was found).
#[inline(never)]
pub(crate) fn terms(f: &Fit) -> (usize, Option<f64>, Option<f64>) {
    let (mut n, mut m, mut i) = (0usize, 0.0, 0.0);
    for s in f.sticks.iter().filter(|s| s.obs.is_some()) {
        n += 1;
        m += s.t_mass;
        i += s.t_int;
    }
    let mean = |v: f64| (n > 0).then(|| v / n as f64);
    (n, mean(m), mean(i))
}

fn sticks_json(o: &mut Out, f: &Fit, rel: impl Fn(f64) -> f64) {
    for (i, s) in f.sticks.iter().enumerate() {
        let open = if i > 0 { ",{\"off\":" } else { "{\"off\":" };
        ki(o, open, i64::from(s.off));
        kn(o, ",\"mz_theo\":", Some(s.mz), 5);
        kn(o, ",\"rel_theo\":", Some(s.rel), 3);
        o.raw(if s.obs.is_some() {
            ",\"found\":true"
        } else {
            ",\"found\":false"
        });
        let ob = s.obs.map(|x| (x.mz, x.y, rel(x.y)));
        for (key, v, dec) in [
            (",\"mz_obs\":", ob.map(|x| x.0), 5),
            (",\"int_obs\":", ob.map(|x| x.1), RAW),
            (",\"rel_obs\":", ob.map(|x| x.2), 3),
            (",\"d_mz_da\":", ob.map(|x| x.0 - s.mz), 5),
            (",\"d_mz_ppm\":", ob.map(|x| (x.0 - s.mz) / s.mz * 1e6), 2),
            (",\"d_rel\":", ob.map(|x| x.2 - s.rel), 3),
            (
                ",\"d_rel_pct\":",
                ob.map(|x| 100.0 * (x.2 - s.rel) / s.rel),
                2,
            ),
        ] {
            kn(o, key, v, dec);
        }
        o.raw("}");
    }
}

fn answer(r: &Request, f: &Fit) -> String {
    let (p, mut o) = (&r.params, Out::default());
    ks(&mut o, "{\"schema\":\"iso-fit/1\",\"formula\":", &r.formula);
    ks(&mut o, ",\"adduct\":", &r.adduct);
    o.raw(",\"n\":{");
    for (i, (el, k)) in f.n.iter().enumerate() {
        ks(&mut o, if i > 0 { "," } else { "" }, el);
        ki(&mut o, ":", *k);
    }
    ki(&mut o, "},\"z\":", i64::from(f.z));
    o.raw(if f.profile {
        ",\"kind\":{\"value\":\"profile\""
    } else {
        ",\"kind\":{\"value\":\"centroid\""
    });
    o.raw(if p.profile.is_some() {
        ",\"source\":\"given\""
    } else {
        ",\"source\":\"spacing\""
    });
    kn(&mut o, ",\"median_step_da\":", f.step, 5);
    o.raw("},\"params\":[");
    params_json(&mut o, p, &r.given);
    let rel = |y: f64| if f.factor > 0.0 { y / f.factor } else { 0.0 };
    o.raw("],\"sticks\":[");
    sticks_json(&mut o, f, rel);
    o.raw("],\"unexplained\":[");
    for (i, u) in f.unexplained.iter().enumerate() {
        let open = if i > 0 { ",{\"mz\":" } else { "{\"mz\":" };
        kn(&mut o, open, Some(u.mz), 5);
        kn(&mut o, ",\"int\":", Some(u.y), RAW);
        kn(&mut o, ",\"rel\":", Some(rel(u.y)), 3);
        o.raw("}");
    }
    kn(&mut o, "],\"scale\":{\"factor\":", Some(f.factor), RAW);
    ks(&mut o, ",\"how\":", how_text(f));
    kn(&mut o, "},\"window\":{\"mz0\":", Some(f.window.0), 5);
    kn(&mut o, ",\"mz1\":", Some(f.window.1), 5);
    kn(&mut o, ",\"y_top\":", Some(f.window.2), RAW);
    let (found, mass, intensity) = terms(f);
    kn(&mut o, "},\"score\":{\"value\":", Some(f.score), 4);
    kn(&mut o, ",\"mass\":", mass, 4);
    kn(&mut o, ",\"intensity\":", intensity, 4);
    ki(&mut o, ",\"found\":", found as i64);
    ki(&mut o, ",\"sticks\":", f.sticks.len() as i64);
    ki(&mut o, ",\"unexplained\":", f.unexplained.len() as i64);
    o.raw("},\"warnings\":[");
    if f.mono_missing {
        ks(&mut o, "{\"key\":", NO_MONO);
        kn(&mut o, ",\"mz\":", Some(f.sticks[0].mz), 5);
        o.raw("}");
    }
    if found < 2 {
        ks(
            &mut o,
            if f.mono_missing {
                ",{\"key\":"
            } else {
                "{\"key\":"
            },
            FEW,
        );
        ki(&mut o, ",\"found\":", found as i64);
        o.raw("}");
    }
    o.raw("]}");
    o.0
}

pub fn fit_text(request: &str) -> Result<String> {
    let r = read(request)?;
    let f = fit(&r.mz, &r.y, &r.formula, &r.adduct, &r.params)?;
    Ok(if r.csv {
        crate::isofit_csv::csv(&r, &f)
    } else {
        answer(&r, &f)
    })
}
