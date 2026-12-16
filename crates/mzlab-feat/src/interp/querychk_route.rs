//! The request and the JSON answer of `querychecks/1` (`querychk::run`): one flat request object in, one document out. The page (`.wasm` `querychk`), the app and
//! `mzlab-cli ms2 checks` all call `route`, so the bytes are the same. Errors are the engine's `Error` (a key), never a text.

use super::querychk::{run, Checks, Query, SCHEMA};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, write_value, Out, Value};

/// Largest MS1 list and formula list a request may carry.
pub const MAX_PEAKS: usize = 20000;
pub const MAX_FORMULAS: usize = 200;

fn bad() -> Error {
    Error::new("err.querychk.query")
}

fn finite(v: Option<&Value>) -> Result<Option<f64>> {
    match v {
        None => Ok(None),
        Some(x) if x.is_null() => Ok(None),
        Some(x) => x.f64().filter(|n| n.is_finite()).map(Some).ok_or_else(bad),
    }
}

/// The request as the caller wrote it; `Query` borrows from it.
pub struct Request {
    pub precursor: f64,
    pub window: Option<(f64, f64)>,
    pub ms1: Vec<(f64, f64)>,
    pub formulas: Vec<String>,
    pub charge: i32,
    pub hr: bool,
    /// The JSON text of the caller's `tag`, returned as it came.
    pub tag: String,
}

impl Request {
    pub fn from_json(src: &str) -> Result<Request> {
        let v = parse(src.as_bytes()).map_err(|_| bad())?;
        let precursor = finite(v.get("precursor"))?
            .filter(|m| *m > 0.0)
            .ok_or_else(bad)?;
        let window = match v.get("window").filter(|w| !w.is_null()) {
            None => None,
            Some(w) => {
                let (a, b) = (w.at(0).and_then(Value::f64), w.at(1).and_then(Value::f64));
                match (a, b) {
                    (Some(a), Some(b)) if a.is_finite() && b.is_finite() && a < b => Some((a, b)),
                    _ => return Err(bad()),
                }
            }
        };
        let Some(Value::Arr(list)) = v.get("ms1") else {
            return Err(bad());
        };
        if list.len() > MAX_PEAKS {
            return Err(bad());
        }
        let mut ms1 = Vec::with_capacity(list.len());
        for p in list {
            match (p.at(0).and_then(Value::f64), p.at(1).and_then(Value::f64)) {
                (Some(m), Some(i)) if m.is_finite() && i.is_finite() && m > 0.0 && i >= 0.0 => {
                    ms1.push((m, i))
                }
                _ => return Err(bad()),
            }
        }
        let mut formulas = Vec::new();
        match v.get("formulas") {
            None => {}
            Some(Value::Arr(l)) if l.len() <= MAX_FORMULAS => {
                for f in l {
                    formulas.push(f.str().ok_or_else(bad)?.to_string());
                }
            }
            _ => return Err(bad()),
        }
        let charge = match finite(v.get("charge"))? {
            None => 1,
            Some(c) if c.fract() == 0.0 && c != 0.0 && c.abs() <= 8.0 => c as i32,
            Some(_) => return Err(bad()),
        };
        let hr = match v.get("hr") {
            None => true,
            Some(x) => x.bool().ok_or_else(bad)?,
        };
        let mut tag = "null".to_string();
        if let Some(t) = v.get("tag") {
            let mut o = Out::default();
            write_value(&mut o, t);
            tag = o.0;
        }
        Ok(Request {
            precursor,
            window,
            ms1,
            formulas,
            charge,
            hr,
            tag,
        })
    }
}

fn write(r: &Request, c: &Checks) -> String {
    let mut j = Out::default();
    j.raw("{\"schema\":")
        .str(SCHEMA)
        .raw(",\"tag\":")
        .raw(&r.tag);
    j.raw(",\"precursor\":").num(r.precursor);
    j.raw(",\"hr\":").raw(if r.hr { "true" } else { "false" });
    j.raw(",\"purity\":")
        .opt(c.purity.map(|p| (p * 1e4).round() / 1e4));
    j.raw(",\"chimeric\":")
        .raw(if c.chimeric { "true" } else { "false" });
    j.raw(",\"isotopes\":[");
    for (i, x) in c.isotopes.iter().enumerate() {
        j.raw(if i > 0 { "," } else { "" });
        j.raw("{\"formula\":").str(&x.formula);
        j.raw(",\"score\":").opt(x.score);
        j.raw(",\"error\":");
        match &x.error {
            Some(e) => j.str(e),
            None => j.raw("null"),
        };
        j.raw("}");
    }
    j.raw("]}");
    j.0
}

pub fn run_request(r: &Request) -> String {
    let fs: Vec<&str> = r.formulas.iter().map(String::as_str).collect();
    let c = run(&Query {
        precursor: r.precursor,
        window: r.window,
        ms1: &r.ms1,
        formulas: &fs,
        charge: r.charge,
        hr: r.hr,
    });
    write(r, &c)
}

/// The request as JSON text (what `from_json` reads back): lets the CLI options go through the same checks as a request file.
pub fn to_json(r: &Request) -> String {
    let mut j = Out::default();
    j.raw("{\"precursor\":").num(r.precursor);
    if let Some((a, b)) = r.window {
        j.raw(",\"window\":[").num(a).raw(",").num(b).raw("]");
    }
    j.raw(",\"ms1\":[");
    for (i, (m, y)) in r.ms1.iter().enumerate() {
        j.raw(if i > 0 { ",[" } else { "[" })
            .num(*m)
            .raw(",")
            .num(*y)
            .raw("]");
    }
    j.raw("],\"formulas\":[");
    for (i, f) in r.formulas.iter().enumerate() {
        j.raw(if i > 0 { "," } else { "" }).str(f);
    }
    j.raw("],\"charge\":").int(i64::from(r.charge));
    j.raw(",\"hr\":").raw(if r.hr { "true" } else { "false" });
    j.raw(",\"tag\":").raw(&r.tag).raw("}");
    j.0
}

/// `run_request` on the JSON text of a request (the entry the `.wasm`, the app and the CLI share).
pub fn route(src: &str) -> Result<String> {
    Ok(run_request(&Request::from_json(src)?))
}

#[cfg(test)]
#[path = "querychk_route_tests.rs"]
mod tests;
