//! The text form of a background correction (`--background SPEC` of the CLI, the same words the site shows) and its application to a list of samples
//! (`[{"name","transitions":[{"rt":[..],"y":[..],..}]}]`, the input of `peak table`). Every automatic choice is returned as a log line.
use crate::json::{parse, write_value, Out, Value};
use crate::trace_fondo::{apply, Fondo, Stat, ZONE_MIN};

/// SPEC grammar: `auto[:w=MIN][,zd=MIN]` (SNIP, default w=1, zone=0.5), `mean:A-B`, `median:A-B`, `line:A-B,C-D` (times in minutes).
pub const GRAMMAR: &str =
    "auto[:w=MIN,zd=MIN] | poly[:order=N,below=PCT,tol=T] | mean:A-B | median:A-B | line:A-B,C-D";

fn num(s: &str, what: &str) -> Result<f64, String> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or_else(|| {
            format!("background {what} needs a number of minutes, 0 or more, not \"{s}\"")
        })
}

fn stretch(s: &str) -> Result<(f64, f64), String> {
    let (a, b) = s
        .split_once('-')
        .ok_or_else(|| format!("background stretch \"{s}\" needs the form A-B (minutes)"))?;
    let (a, b) = (num(a, "stretch start")?, num(b, "stretch end")?);
    if b < a {
        return Err(format!("background stretch {a}-{b} ends before it starts"));
    }
    Ok((a, b))
}

/// Parses a SPEC (see `GRAMMAR`); the error names what is wrong.
pub fn parse_spec(spec: &str) -> Result<Fondo, String> {
    let (mode, rest) = spec.split_once(':').map_or((spec, ""), |(m, r)| (m, r));
    match mode {
        "auto" => {
            let (mut w, mut zd) = (1.0, None);
            for kv in rest.split(',').filter(|s| !s.is_empty()) {
                match kv.split_once('=') {
                    Some(("w", v)) => {
                        w = num(v, "w").and_then(|v| {
                            if v > 0.0 {
                                Ok(v)
                            } else {
                                Err("background w must be above 0".to_string())
                            }
                        })?
                    }
                    Some(("zd", v)) => zd = Some(num(v, "zd")?),
                    _ => {
                        return Err(format!(
                            "background auto takes w=MIN and zd=MIN, not \"{kv}\""
                        ))
                    }
                }
            }
            Ok(Fondo::Auto { w, zd })
        }
        "poly" => {
            let (mut order, mut below, mut tol) = (3u8, 10.0, 0.001);
            for kv in rest.split(',').filter(|s| !s.is_empty()) {
                let bad = || {
                    format!(
                        "background poly takes order=1..8, below=0..100 and tol>0, not \"{kv}\""
                    )
                };
                match kv.split_once('=') {
                    Some(("order", v)) => {
                        order = v
                            .trim()
                            .parse()
                            .ok()
                            .filter(|o| (1..=8).contains(o))
                            .ok_or_else(bad)?
                    }
                    Some(("below", v)) => {
                        below = v
                            .trim()
                            .parse()
                            .ok()
                            .filter(|b| (0.0..=100.0).contains(b))
                            .ok_or_else(bad)?
                    }
                    Some(("tol", v)) => {
                        tol = v
                            .trim()
                            .parse()
                            .ok()
                            .filter(|t: &f64| t.is_finite() && *t > 0.0)
                            .ok_or_else(bad)?
                    }
                    _ => return Err(bad()),
                }
            }
            Ok(Fondo::Poly { order, below, tol })
        }
        "mean" | "median" => Ok(Fondo::Tract {
            stat: if mode == "mean" {
                Stat::Mean
            } else {
                Stat::Median
            },
            a: stretch(rest)?,
            b: None,
        }),
        "line" => {
            let (a, b) = rest
                .split_once(',')
                .ok_or("background line needs two stretches: line:A-B,C-D")?;
            Ok(Fondo::Tract {
                stat: Stat::Line,
                a: stretch(a)?,
                b: Some(stretch(b)?),
            })
        }
        _ => Err(format!("unknown background \"{spec}\": use {GRAMMAR}")),
    }
}

/// The wasm form of a background: `[mode, w, zd (NaN = default), a0, a1, b0, b1]` with mode 1 = auto, 2 = mean, 3 = median, 4 = line, 5 = poly (`[5, order, below, tol]`); `None` for any other mode.
pub fn from_slice(p: &[f64]) -> Option<Fondo> {
    let g = |i: usize| p.get(i).copied().unwrap_or(f64::NAN);
    let a = (g(3), g(4));
    match g(0) as i64 {
        1 => Some(Fondo::Auto {
            w: if g(1) > 0.0 { g(1) } else { 1.0 },
            zd: Some(g(2)).filter(|z| z.is_finite()),
        }),
        2 => Some(Fondo::Tract {
            stat: Stat::Mean,
            a,
            b: None,
        }),
        3 => Some(Fondo::Tract {
            stat: Stat::Median,
            a,
            b: None,
        }),
        5 => Some(Fondo::Poly {
            order: g(1).clamp(1.0, 8.0) as u8,
            below: if g(2).is_finite() {
                g(2).clamp(0.0, 100.0)
            } else {
                10.0
            },
            tol: if g(3) > 0.0 { g(3) } else { 0.001 },
        }),
        4 => Some(Fondo::Tract {
            stat: Stat::Line,
            a,
            b: Some((g(5), g(6))),
        }),
        _ => None,
    }
}

/// The parameters as the CLI prints them back (defaults filled in), as JSON text.
pub fn params_json(fo: &Fondo) -> String {
    let mut o = Out::default();
    match *fo {
        Fondo::Auto { w, zd } => {
            o.raw("{\"mode\":\"auto\",\"w_min\":")
                .num(w)
                .raw(",\"zone_min\":")
                .num(zd.unwrap_or(ZONE_MIN))
                .raw("}");
        }
        Fondo::Poly { order, below, tol } => {
            o.raw("{\"mode\":\"poly\",\"order\":")
                .num(order as f64)
                .raw(",\"below_pct\":")
                .num(below)
                .raw(",\"tol\":")
                .num(tol)
                .raw("}");
        }
        Fondo::Tract { stat, a, b } => {
            let m = match stat {
                Stat::Mean => "mean",
                Stat::Median => "median",
                Stat::Line => "line",
            };
            o.raw("{\"mode\":\"")
                .raw(m)
                .raw("\",\"stretch_min\":")
                .floats(&[a.0, a.1])
                .raw(",\"stretch2_min\":");
            match b {
                Some(b) => o.floats(&[b.0, b.1]),
                None => o.raw("null"),
            };
            o.raw("}");
        }
    }
    o.0
}

fn key<'a>(v: &'a mut Value, k: &str) -> Option<&'a mut Value> {
    match v {
        Value::Obj(m) => m.iter_mut().find(|(n, _)| n == k).map(|(_, x)| x),
        _ => None,
    }
}

fn nums(v: Option<&Value>) -> Vec<f64> {
    v.map_or(Vec::new(), |a| {
        a.arr().iter().map(|n| n.f64().unwrap_or(0.0)).collect()
    })
}

/// One transition: its `y` becomes the corrected values; the log line says what was found, or why nothing was applied (too short: kept raw).
fn correct_trace(t: &mut Value, fo: &Fondo, what: &str) -> String {
    let (x, y) = (nums(t.get("rt")), nums(t.get("y")));
    let Some(c) = apply(&x, &y, fo) else {
        return format!("{what}: no background applied (trace too short), left raw");
    };
    if let Some(slot) = key(t, "y") {
        *slot = Value::Arr(c.y.iter().map(|v| Value::Num(*v)).collect());
    }
    match (c.baseline, c.levels) {
        (Some((lo, hi)), _) => format!("{what}: automatic baseline {lo:.1} to {hi:.1}"),
        (_, Some((l, Some(l2)))) => format!("{what}: line from level {l:.1} to {l2:.1}"),
        (_, Some((l, None))) => format!("{what}: level {l:.1}"),
        _ => format!("{what}: corrected"),
    }
}

/// Applies `fo` to the `rt`/`y` of every transition of the samples in `text`; returns the new text and one log line per trace.
/// The traces keep their other members.
pub fn correct_samples(text: &str, fo: &Fondo) -> Result<(String, Vec<String>), String> {
    let mut doc = parse(text.as_bytes()).map_err(|_| "traces are not JSON".to_string())?;
    let mut log = Vec::new();
    let Value::Arr(samples) = &mut doc else {
        return Err("traces are not a list of samples".into());
    };
    for s in samples {
        let name = s.get("name").and_then(Value::str).unwrap_or("").to_string();
        let Some(Value::Arr(trs)) = key(s, "transitions") else {
            continue;
        };
        for (k, t) in trs.iter_mut().enumerate() {
            log.push(correct_trace(t, fo, &format!("{name} trace {k}")));
        }
    }
    let mut o = Out::default();
    write_value(&mut o, &doc);
    Ok((o.0, log))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_parse_and_name_errors() {
        assert_eq!(parse_spec("auto"), Ok(Fondo::Auto { w: 1.0, zd: None }));
        assert_eq!(
            parse_spec("auto:w=2,zd=0.8"),
            Ok(Fondo::Auto {
                w: 2.0,
                zd: Some(0.8)
            })
        );
        assert_eq!(
            parse_spec("line:0.2-1,5-6"),
            Ok(Fondo::Tract {
                stat: Stat::Line,
                a: (0.2, 1.0),
                b: Some((5.0, 6.0))
            })
        );
        assert!(parse_spec("median:3-1")
            .unwrap_err()
            .contains("ends before"));
        assert!(parse_spec("snip").unwrap_err().contains("auto["));
        assert_eq!(
            parse_spec("poly"),
            Ok(Fondo::Poly {
                order: 3,
                below: 10.0,
                tol: 0.001
            })
        );
        assert!(parse_spec("poly:order=9").is_err() && parse_spec("poly:below=101").is_err());
        assert!(parse_spec("auto:x=1").is_err() && parse_spec("line:1-2").is_err());
        assert_eq!(
            params_json(&parse_spec("auto").unwrap()),
            "{\"mode\":\"auto\",\"w_min\":1,\"zone_min\":0.5}"
        );
    }

    #[test]
    fn the_wasm_form_equals_the_text_form() {
        let n = f64::NAN;
        assert_eq!(
            from_slice(&[1.0, 2.0, n, 0.0, 0.0, 0.0, 0.0]),
            parse_spec("auto:w=2").ok()
        );
        assert_eq!(
            from_slice(&[4.0, 1.0, n, 0.2, 1.0, 5.0, 6.0]),
            parse_spec("line:0.2-1,5-6").ok()
        );
        assert_eq!(
            from_slice(&[5.0, 4.0, 20.0, 0.01]),
            parse_spec("poly:order=4,below=20,tol=0.01").ok()
        );
        assert_eq!(from_slice(&[0.0]), None);
    }

    #[test]
    fn samples_are_corrected_and_logged() {
        let t = "[{\"name\":\"a\",\"transitions\":[{\"rt\":[0,1,2,3,4,5,6,7,8,9],\"y\":[5,5,5,5,5,5,5,5,5,5],\"q1\":1},{\"rt\":[0,1],\"y\":[1,1]}]}]";
        let (out, log) = correct_samples(t, &parse_spec("mean:0-9").unwrap()).unwrap();
        assert!(
            out.contains("\"y\":[0,0,0,0,0,0,0,0,0,0]") && out.contains("\"q1\":1"),
            "{out}"
        );
        assert_eq!(log.len(), 2);
        let (_, log) = correct_samples(t, &parse_spec("auto").unwrap()).unwrap();
        assert!(log[1].contains("left raw"), "{log:?}");
    }
}
