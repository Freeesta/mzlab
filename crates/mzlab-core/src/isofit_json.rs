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
fn points(v: &Value) -> Result<(Vec<f64>, Vec<f64>)> {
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
}

pub fn read(text: &str) -> Result<Request> {
    let v = parse(text.as_bytes()).map_err(|_| input("request"))?;
    let known =
        |k: &str| PARAMS.contains(&k) || TEXTS.contains(&k) || ["mz", "y", "points"].contains(&k);
    if let Some((k, _)) = v.entries().iter().find(|(k, _)| !known(k)) {
        return Err(Error::new("err.iso.fit.param").with("name", k));
    }
    let text_of = |k: &'static str| match v.get(k) {
        None => Ok(None),
        Some(x) => x.str().map(Some).ok_or_else(|| value(k)),
    };
    let ion = |k: &'static str| Error::new("err.iso.fit.ion").with("what", k);
    let formula = text_of("formula")?.ok_or_else(|| ion("formula"))?;
    let adduct = text_of("adduct")?.ok_or_else(|| ion("adduct"))?;
    let mut given = Vec::new();
    let hr = match text_of("mode")? {
        None | Some("unit") => false,
        Some("hr") => true,
        Some(_) => return Err(value("mode")),
    };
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
    for name in PARAMS {
        let Some(x) = v.get(name) else { continue };
        // the resolving power may be 0 (the whole fine structure); every other value is above zero
        let n = x
            .f64()
            .filter(|n| n.is_finite() && (*n > 0.0 || (name == "r200" && *n == 0.0)));
        let n = n.ok_or_else(|| value(name))?;
        given.push(name);
        match name {
            "min_rel" => p.min_rel = n,
            "tol_da" => p.tol_da = n,
            "tol_ppm" => p.tol_ppm = n,
            "margin" => p.margin = n,
            "sigma_da" => p.sigma_da = n,
            "sigma_ppm" => p.sigma_ppm = n,
            "sigma_int" => p.sigma_int = n,
            "r200" if n > 0.0 => p.width = Width::R200(n),
            "r200" => p.width = Width::None,
            "width_da" => p.width = Width::Da(n),
            _ => p.width = Width::Ppm(n),
        }
    }
    let widths = ["r200", "width_da", "width_ppm"];
    if given.iter().filter(|g| widths.contains(g)).count() > 1 {
        return Err(value("width_da"));
    }
    if !hr && given.iter().any(|g| widths.contains(g)) {
        return Err(value("mode"));
    }
    if p.min_rel > 100.0 {
        return Err(value("min_rel"));
    }
    let (mz, y) = points(&v)?;
    Ok(Request {
        mz,
        y,
        formula: formula.to_string(),
        adduct: adduct.to_string(),
        params: p,
        given,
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
        o.num(v).raw("}");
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
        o.num(v).raw("}");
    }
}

/// The sticks of the answer: theoretical, observed and their differences (null where no peak was paired).
fn sticks_json(o: &mut Out, f: &Fit, rel: impl Fn(f64) -> f64) {
    for (i, s) in f.sticks.iter().enumerate() {
        o.raw(if i > 0 { ",{\"off\":" } else { "{\"off\":" })
            .int(i64::from(s.off));
        o.raw(",\"mz_theo\":").num(round(s.mz, 5));
        o.raw(",\"rel_theo\":").num(round(s.rel, 3));
        o.raw(",\"found\":")
            .raw(if s.obs.is_some() { "true" } else { "false" });
        let ob = s.obs.map(|x| (x.mz, x.y, rel(x.y)));
        o.raw(",\"mz_obs\":").opt(ob.map(|x| round(x.0, 5)));
        o.raw(",\"int_obs\":").opt(ob.map(|x| x.1));
        o.raw(",\"rel_obs\":").opt(ob.map(|x| round(x.2, 3)));
        o.raw(",\"d_mz_da\":").opt(ob.map(|x| round(x.0 - s.mz, 5)));
        o.raw(",\"d_mz_ppm\":")
            .opt(ob.map(|x| round((x.0 - s.mz) / s.mz * 1e6, 2)));
        o.raw(",\"d_rel\":").opt(ob.map(|x| round(x.2 - s.rel, 3)));
        o.raw(",\"d_rel_pct\":")
            .opt(ob.map(|x| round(100.0 * (x.2 - s.rel) / s.rel, 2)));
        o.raw("}");
    }
}

fn answer(r: &Request, f: &Fit) -> String {
    let (p, mut o) = (&r.params, Out::default());
    o.raw("{\"schema\":\"iso-fit/1\",\"formula\":")
        .str(&r.formula);
    o.raw(",\"adduct\":").str(&r.adduct).raw(",\"n\":{");
    for (i, (el, k)) in f.n.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).str(el).raw(":").int(*k);
    }
    o.raw("},\"z\":").int(i64::from(f.z));
    o.raw(",\"kind\":{\"value\":")
        .str(if f.profile { "profile" } else { "centroid" });
    o.raw(",\"source\":").str(if p.profile.is_some() {
        "given"
    } else {
        "spacing"
    });
    o.raw(",\"median_step_da\":")
        .opt(f.step.map(|s| round(s, 5)))
        .raw("}");
    o.raw(",\"params\":[");
    params_json(&mut o, p, &r.given);
    let rel = |y: f64| if f.factor > 0.0 { y / f.factor } else { 0.0 };
    o.raw("],\"sticks\":[");
    sticks_json(&mut o, f, rel);
    o.raw("],\"unexplained\":[");
    for (i, u) in f.unexplained.iter().enumerate() {
        o.raw(if i > 0 { ",{\"mz\":" } else { "{\"mz\":" })
            .num(round(u.mz, 5));
        o.raw(",\"int\":").num(u.y);
        o.raw(",\"rel\":").num(round(rel(u.y), 3)).raw("}");
    }
    o.raw("],\"scale\":{\"factor\":").num(f.factor);
    o.raw(",\"how\":").str(match f.how {
        How::Fit => "fit",
        How::Mono => "mono",
        How::WindowTop => "window_top",
    });
    o.raw("},\"window\":{\"mz0\":").num(round(f.window.0, 5));
    o.raw(",\"mz1\":").num(round(f.window.1, 5));
    o.raw(",\"y_top\":").num(f.window.2);
    let found: Vec<_> = f.sticks.iter().filter(|s| s.obs.is_some()).collect();
    let mean = |v: f64| (!found.is_empty()).then(|| round(v / found.len() as f64, 4));
    o.raw("},\"score\":{\"value\":").num(round(f.score, 4));
    o.raw(",\"mass\":")
        .opt(mean(found.iter().map(|s| s.t_mass).sum()));
    o.raw(",\"intensity\":")
        .opt(mean(found.iter().map(|s| s.t_int).sum()));
    o.raw(",\"found\":").int(found.len() as i64);
    o.raw(",\"sticks\":").int(f.sticks.len() as i64);
    o.raw(",\"unexplained\":").int(f.unexplained.len() as i64);
    o.raw("},\"warnings\":[");
    if f.mono_missing {
        o.raw("{\"key\":").str(NO_MONO);
        o.raw(",\"mz\":").num(round(f.sticks[0].mz, 5)).raw("}");
    }
    if found.len() < 2 {
        o.raw(if f.mono_missing { "," } else { "" });
        o.raw("{\"key\":").str(FEW);
        o.raw(",\"found\":").int(found.len() as i64).raw("}");
    }
    o.raw("]}");
    o.0
}

/// The `iso-fit/1` text of a request text: the one function site, app and CLI call.
pub fn fit_text(request: &str) -> Result<String> {
    let r = read(request)?;
    let f = fit(&r.mz, &r.y, &r.formula, &r.adduct, &r.params)?;
    Ok(answer(&r, &f))
}
