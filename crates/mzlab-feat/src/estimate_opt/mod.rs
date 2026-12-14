//! The pieces of `estimate --optimize` that read no file, shared by the CLI, the site (`hr` `.wasm`) and the app: the subset rule, the grid of trials
//! around the measured values, the components of a trial's table and the `estimate-opt/1` answer. The CLI runs the trials itself; the page runs each trial
//! as a Flow plan and hands the aligned tables back here, so the three give the same bytes (`plan_text`, `parts_text`, `render_text`).

use crate::sortc::SortC;
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{self, Value};
use mzlab_core::jsonb::{opt, text, write, Obj};

pub mod out;
pub mod score;

pub use out::{render, Run};
pub use score::{parts, score, Parts, Weights};

pub const DEFAULT_FILES: usize = 4;
const FLOOR_FACTORS: [f64; 3] = [0.5, 1.0, 2.0];
const HEIGHT_FACTORS: [f64; 4] = [0.25, 0.5, 1.0, 2.0];
const TOL_FACTORS: [f64; 2] = [0.5, 2.0];
const POINTS: [u32; 2] = [3, 8];
const POINTS_NOW: u32 = 5;
pub const RULE: &str =
    "the first blank, the first QC, then the other files evenly spread in the order given";

/// The values of one trial.
#[derive(Clone, Debug, PartialEq)]
pub struct Trial {
    pub label: String,
    pub floor: f64,
    pub min_height: f64,
    pub ppm: Option<f64>,
    pub min_points: u32,
}

/// The measured values the grid is made around.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Center {
    pub floor: f64,
    pub min_height: f64,
    pub ppm: Option<f64>,
}

/// 4 significant figures, the way `estimate` writes its values.
fn sig4(x: f64) -> f64 {
    format!("{x:.3e}").parse().unwrap_or(x)
}

/// The indexes of the files of the subset (ascending): the first blank, the first QC, then the rest evenly spread over what is left.
pub fn subset(roles: &[String], n: usize) -> Vec<usize> {
    let mut picked: Vec<usize> = ["blank", "qc"]
        .iter()
        .filter_map(|kind| roles.iter().position(|r| r == kind))
        .take(n)
        .collect();
    let rest: Vec<usize> = (0..roles.len()).filter(|k| !picked.contains(k)).collect();
    let want = n.saturating_sub(picked.len()).min(rest.len());
    for j in 0..want {
        let at = if want > 1 {
            (j * (rest.len() - 1) + (want - 1) / 2) / (want - 1)
        } else {
            0
        };
        picked.push(rest[at]);
    }
    picked.sortc();
    picked.dedup();
    picked
}

/// The role of each file from its name (`samples::propose`): `blank`, `qc`, `sample`, ...
pub fn roles_of(names: &[String]) -> Vec<String> {
    let pairs: Vec<(String, String)> = names.iter().map(|n| (n.clone(), String::new())).collect();
    crate::samples::propose(&pairs)
        .into_iter()
        .map(|s| s.kind)
        .collect()
}

/// The trials: the measured values first, then the 3 x 4 grid of the floor and the minimum height, then the tolerance and the points of a peak one at a time.
pub fn grid(c: &Center) -> Vec<Trial> {
    let base = |label: String, f: f64, h: f64| Trial {
        label,
        floor: sig4(c.floor * f),
        min_height: sig4(c.min_height * h),
        ppm: c.ppm,
        min_points: POINTS_NOW,
    };
    let mut v = vec![base("measured".into(), 1.0, 1.0)];
    for f in FLOOR_FACTORS {
        for h in HEIGHT_FACTORS {
            if f != 1.0 || h != 1.0 {
                v.push(base(format!("floor x{f} min_height x{h}"), f, h));
            }
        }
    }
    if let Some(p) = c.ppm {
        for k in TOL_FACTORS {
            v.push(Trial {
                label: format!("ppm x{k}"),
                ppm: Some(sig4(p * k)),
                ..base(String::new(), 1.0, 1.0)
            });
        }
    }
    for m in POINTS {
        v.push(Trial {
            label: format!("min_points {m}"),
            min_points: m,
            ..base(String::new(), 1.0, 1.0)
        });
    }
    v
}

/// The `features.detect` preset a trial runs under, as the map panel's plan has it: `hr` on the ppm axis, `lr` on the unit axis.
pub fn preset_id(ppm: bool) -> &'static str {
    if ppm {
        "hr"
    } else {
        "lr"
    }
}

/// The values of that preset that a trial does not set itself (`crate::steps`, the registry Flow reads).
fn preset_values(ppm: bool) -> Vec<(&'static str, Value)> {
    let id = preset_id(ppm);
    crate::steps::registry()
        .into_iter()
        .find(|s| s.id == "features.detect")
        .and_then(|s| s.presets.into_iter().find(|p| p.id == id))
        .map_or_else(Vec::new, |p| {
            p.params
                .into_iter()
                .filter(|(k, _)| !matches!(*k, "floor" | "min_height" | "min_points"))
                .collect()
        })
}

/// The layers of the recipe text one trial runs with: the preset's values, then the trial's (the recipe the panel's Flow plan gives the same trial).
pub fn params_text(t: &Trial) -> String {
    let detect = preset_values(t.ppm.is_some())
        .into_iter()
        .fold(Obj::new(), |o, (k, v)| o.put(k, v))
        .n("floor", t.floor)
        .n("min_height", t.min_height)
        .n("min_points", f64::from(t.min_points))
        .done();
    let mut layers = vec![Obj::new()
        .put("step", text("features.detect"))
        .put("params", detect)
        .done()];
    if let Some(p) = t.ppm {
        layers.push(
            Obj::new()
                .put("step", text("features.align"))
                .put("params", Obj::new().n("ppm", p).done())
                .done(),
        );
    }
    write(&Obj::new().put("layers", Value::Arr(layers)).done())
}

/// The measured floor, minimum height and (on the ppm axis) tolerance, from the aggregate `estimate/1` of the subset (`estimates::route`).
pub fn center_of(doc: &Value) -> Result<Center> {
    let param = |step: &str, name: &str| {
        doc.get("params")
            .map_or(&[][..], Value::arr)
            .iter()
            .find(|p| {
                p.get("step").and_then(Value::str) == Some(step)
                    && p.get("param").and_then(Value::str) == Some(name)
            })
            .and_then(|p| p.get("value"))
            .and_then(Value::f64)
    };
    let da = doc
        .get("summary")
        .and_then(|s| s.get("axis"))
        .and_then(Value::str)
        == Some("Da");
    match (
        param("features.detect", "floor"),
        param("features.detect", "min_height"),
    ) {
        (Some(floor), Some(min_height)) => Ok(Center {
            floor,
            min_height,
            ppm: (!da).then(|| param("features.align", "ppm").unwrap_or(5.0)),
        }),
        _ => Err(Error::new("err.cli.estimate.optCenter")),
    }
}

/// `--set` lines of a trial, the form `estimate` prints.
pub fn set_lines(t: &Trial) -> Vec<String> {
    let mut v = vec![
        format!("detect.floor={}", t.floor),
        format!("detect.min_height={}", t.min_height),
        format!("detect.min_points={}", t.min_points),
    ];
    v.extend(t.ppm.map(|p| format!("align.ppm={p}")));
    v
}

fn trial_value(t: &Trial) -> Value {
    Obj::new()
        .put("label", text(&t.label))
        .n("floor", t.floor)
        .n("min_height", t.min_height)
        .n("min_points", f64::from(t.min_points))
        .put("ppm", opt(t.ppm))
        .done()
}

/// A whole number from 0 (counts and points of the JSON this module writes).
fn whole(v: &Value) -> Option<u64> {
    v.f64()
        .filter(|x| x.fract() == 0.0 && *x >= 0.0 && *x < 1e15)
        .map(|x| x as u64)
}

fn trial_of(v: &Value) -> Option<Trial> {
    Some(Trial {
        label: v.get("label")?.str()?.to_string(),
        floor: v.get("floor")?.f64()?,
        min_height: v.get("min_height")?.f64()?,
        min_points: whole(v.get("min_points")?)? as u32,
        ppm: v.get("ppm").and_then(Value::f64),
    })
}

fn bad(what: &str) -> Error {
    Error::new("err.cli.usage").with("message", format!("estimate-opt: {what}"))
}

/// `estimate-opt-plan/1` of the files `names` (in the order given): the subset of `n` files with their roles, and the grid around `estimate`, the aggregate
/// `estimate/1` the engine gives for those files of the subset (`estimates::route`, `lr_estimate` on the page). The page runs one Flow plan per trial.
pub fn plan_text(names: &[String], n: usize, estimate: Option<&str>) -> Result<String> {
    let roles = roles_of(names);
    let picked = subset(&roles, n.max(1));
    let files = picked
        .iter()
        .map(|&k| {
            Obj::new()
                .i("index", k as i64)
                .put("file", text(&names[k]))
                .put("role", text(&roles[k]))
                .done()
        })
        .collect();
    let mut o = Obj::new()
        .put("schema", text("estimate-opt-plan/1"))
        .put("rule", text(RULE))
        .put("files", Value::Arr(files));
    if let Some(e) = estimate {
        let c = center_of(&json::parse(e.as_bytes())?)?;
        o = o
            .put(
                "measured",
                Obj::new()
                    .n("floor", c.floor)
                    .n("min_height", c.min_height)
                    .put("ppm", opt(c.ppm))
                    .done(),
            )
            .put(
                "trials",
                Value::Arr(grid(&c).iter().map(trial_value).collect()),
            );
    }
    Ok(write(&o.done()))
}

/// The components of one trial's aligned table (`.mzfeat` bytes) as JSON; `roles` the roles of the subset in the order of the table's files.
pub fn parts_text(table: &[u8], roles: &[String]) -> Result<String> {
    let (t, _) =
        crate::store::read_table_from(&mut crate::store::Slice(table), table.len() as u64)?;
    let p = parts(&t, roles);
    Ok(write(
        &Obj::new()
            .i("rows", p.rows as i64)
            .n("shape", p.shape)
            .n("iso", p.iso)
            .put("blank", opt(p.blank))
            .put("cv", opt(p.cv))
            .done(),
    ))
}

fn parts_of(v: &Value) -> Option<Parts> {
    Some(Parts {
        rows: whole(v.get("rows")?)? as usize,
        shape: v.get("shape")?.f64()?,
        iso: v.get("iso")?.f64()?,
        blank: v.get("blank").and_then(Value::f64),
        cv: v.get("cv").and_then(Value::f64),
    })
}

/// `estimate-opt/1` (without the CLI's `citation`) of a plan with measured values, `parts` the JSON array of the `parts_text` of the trials done in the
/// plan's order, the weights (`rows=2,blank=0`, empty = all 1) and whether the run stopped before the last trial.
pub fn render_text(plan: &str, parts: &str, weights: &str, stopped: bool) -> Result<String> {
    let doc = json::parse(plan.as_bytes())?;
    let weights = Weights::parse(weights).map_err(|m| bad(&m))?;
    let trials: Vec<Trial> = doc
        .get("trials")
        .map_or(&[][..], Value::arr)
        .iter()
        .map(trial_of)
        .collect::<Option<_>>()
        .ok_or_else(|| bad("a trial of the plan is not whole"))?;
    let m = doc
        .get("measured")
        .ok_or_else(|| bad("the plan has no measured values"))?;
    let center = (
        m.get("floor").and_then(Value::f64).unwrap_or(0.0),
        m.get("min_height").and_then(Value::f64).unwrap_or(0.0),
        m.get("ppm").and_then(Value::f64),
    );
    let parts = json::parse(parts.as_bytes())?;
    let parts = parts.arr();
    if parts.len() > trials.len() || parts.is_empty() {
        return Err(bad("the parts are not those of the plan's trials"));
    }
    let done = trials
        .iter()
        .zip(parts)
        .map(|(t, p)| {
            Ok((
                t.clone(),
                parts_of(p).ok_or_else(|| bad("parts not whole"))?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let subset = doc
        .get("files")
        .map_or(&[][..], Value::arr)
        .iter()
        .map(|f| {
            let s = |k: &str| f.get(k).and_then(Value::str).unwrap_or("").to_string();
            (s("file"), s("role"))
        })
        .collect();
    let run = Run {
        center,
        weights,
        planned: trials.len(),
        subset,
        rule: RULE,
    };
    Ok(render(&run, &done, stopped, true))
}

#[cfg(test)]
mod tests;
