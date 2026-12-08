//! `mzlab-cli estimate FILE... --optimize [--files N] [--budget TIME] [--weights NAME=N,...]`: detection and alignment on a subset of the files for a small
//! grid of values around the measured ones, each table scored by the components of `estimate_opt_score`. Every trial is printed, ranked, with its
//! components; the best one as `--set` lines. Nothing is applied. The trials run one after the other (the files of a trial in parallel, results in file
//! order), so the answer is the same for any number of workers; `--budget` stops between trials.

use std::path::PathBuf;

use mzlab_core::budget::MemBudget;
use mzlab_core::error::{Error, Result};
use mzlab_core::json::Value;
use mzlab_core::jsonb::{text, write, Obj};
use mzlab_feat::store::Slice;
use mzlab_ops::run::feat::run;

use super::opt_out::{render, Run};
use super::opt_score::{parts, Parts, Weights};
use crate::flow_out::limit as flow_limit;
use crate::{extract, open, Outcome};

const DEFAULT_FILES: usize = 4;
const FLOOR_FACTORS: [f64; 3] = [0.5, 1.0, 2.0];
const HEIGHT_FACTORS: [f64; 4] = [0.25, 0.5, 1.0, 2.0];
const TOL_FACTORS: [f64; 2] = [0.5, 2.0];
const POINTS: [u32; 2] = [3, 8];
const POINTS_NOW: u32 = 5;
const RULE: &str =
    "the first blank, the first QC, then the other files evenly spread in the order given";

/// The values of one trial.
#[derive(Clone)]
pub(super) struct Trial {
    pub label: String,
    pub floor: f64,
    pub min_height: f64,
    pub ppm: Option<f64>,
    pub min_points: u32,
}

/// The measured values the grid is made around.
struct Center {
    floor: f64,
    min_height: f64,
    ppm: Option<f64>,
}

/// 4 significant figures, the way `estimate` writes its values.
fn sig4(x: f64) -> f64 {
    format!("{x:.3e}").parse().unwrap_or(x)
}

/// The indexes of the files of the subset (ascending): the first blank, the first QC, then the rest evenly spread over what is left.
pub(super) fn subset(roles: &[String], n: usize) -> Vec<usize> {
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
    picked.sort_unstable();
    picked.dedup();
    picked
}

/// The trials: the measured values first, then the 3 x 3 grid of the floor and the minimum height, then the tolerance and the points of a peak one at a time.
fn grid(c: &Center) -> Vec<Trial> {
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

/// The layers of the recipe text one trial runs with.
fn params_text(t: &Trial) -> String {
    let detect = Obj::new()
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

/// One trial: detection of the subset, alignment, the components of the table.
fn run_trial(files: &[PathBuf], idxs: &[PathBuf], roles: &[String], t: &Trial) -> Result<Parts> {
    let labels = vec![String::new(); files.len()];
    let (recipe, peaks, weak) = crate::par::detect_indexed(files, &labels, idxs, &params_text(t))?;
    let mut series = crate::par::Series(peaks, weak);
    let mut table = Vec::new();
    let budget = MemBudget::mb(mzlab_core::budget_auto::native_auto_mb());
    run::align_to_par(
        &mut series,
        &budget,
        &recipe,
        &|k| open(&idxs[k]),
        &mut table,
    )?;
    let (aligned, _) = mzlab_feat::store::read_table_from(&mut Slice(&table), table.len() as u64)?;
    Ok(parts(&aligned, roles))
}

/// The measured floor, minimum height and (on the ppm axis) tolerance of the subset, from the `estimate/1` of its files.
fn center_of(files: &[PathBuf]) -> Result<Center> {
    let doc =
        super::estimate_of_files(files).ok_or_else(|| Error::new("err.cli.estimate.optCenter"))?;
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
pub(super) fn set_lines(t: &Trial) -> Vec<String> {
    let mut v = vec![
        format!("detect.floor={}", t.floor),
        format!("detect.min_height={}", t.min_height),
        format!("detect.min_points={}", t.min_points),
    ];
    v.extend(t.ppm.map(|p| format!("align.ppm={p}")));
    v
}

/// The usage error of an option, as `err.cli.usage` says it.
fn usage(message: impl Into<String>) -> Outcome {
    Outcome::fail_error(&Error::new("err.cli.usage").with("message", message.into()))
}

/// The options of the run: the files in the subset, the weights and the time limit in seconds, or the usage error.
fn options(p: &extract::Parsed) -> std::result::Result<(usize, Weights, Option<f64>), String> {
    let n = p.get("--files").map_or(Ok(DEFAULT_FILES), |v| {
        v.parse::<usize>()
            .ok()
            .filter(|n| *n >= 1)
            .ok_or(format!("--files takes a whole number from 1, not {v}"))
    })?;
    let weights = p
        .get("--weights")
        .map_or(Ok(Weights::default()), Weights::parse)?;
    let budget = p.get("--budget").map(flow_limit::parse).transpose()?;
    Ok((n, weights, budget))
}

/// The measured values, the trials done with their components, the size of the grid and whether the limit stopped the run.
type Done = (Center, Vec<(Trial, Parts)>, usize, bool);

/// The trials of the grid on the subset, in order, until the limit.
fn trials_of(sub: &[PathBuf], roles: &[String], limit: Option<&flow_limit::Limit>) -> Result<Done> {
    extract::with_tmp("estimate-opt", |tmp| {
        let idxs: Vec<PathBuf> = (0..sub.len())
            .map(|k| tmp.join(format!("{k}.mzidx")))
            .collect();
        crate::par::index_only(sub, &vec![String::new(); sub.len()], &idxs, "")?;
        let center = center_of(sub)?;
        let (mut done, mut stopped) = (Vec::new(), false);
        let trials = grid(&center);
        for t in &trials {
            // the measured values always run: a budget never leaves the answer without its reference trial
            if limit
                .filter(|_| !done.is_empty())
                .and_then(flow_limit::Limit::expired)
                .is_some()
            {
                stopped = true;
                break;
            }
            eprintln!("trial {} of {}: {}", done.len() + 1, trials.len(), t.label);
            done.push((t.clone(), run_trial(sub, &idxs, roles, t)?));
        }
        Ok((center, done, trials.len(), stopped))
    })
}

pub(super) fn run_optimize(p: &extract::Parsed, files: Vec<PathBuf>, as_json: bool) -> Outcome {
    let (n, weights, budget) = match options(p) {
        Ok(o) => o,
        Err(m) => return usage(m),
    };
    let named: Vec<String> = files
        .iter()
        .map(|f| {
            f.file_name()
                .map_or(String::new(), |s| s.to_string_lossy().into_owned())
        })
        .collect();
    let pairs: Vec<(String, String)> = named.iter().map(|n| (n.clone(), String::new())).collect();
    let roles: Vec<String> = mzlab_feat::samples::propose(&pairs)
        .into_iter()
        .map(|s| s.kind)
        .collect();
    let picked = subset(&roles, n);
    let (sub, sub_roles): (Vec<PathBuf>, Vec<String>) = picked
        .iter()
        .map(|&k| (files[k].clone(), roles[k].clone()))
        .unzip();
    let limit = budget.map(|s| flow_limit::Limit::new(s, flow_limit::wall()));
    let (center, done, planned, stopped) = match trials_of(&sub, &sub_roles, limit.as_ref()) {
        Ok(m) => m,
        Err(e) => return Outcome::fail_error(&e),
    };
    let run = Run {
        center: (center.floor, center.min_height, center.ppm),
        weights,
        planned,
        subset: picked
            .iter()
            .map(|&k| (named[k].clone(), roles[k].clone()))
            .collect(),
        rule: RULE,
    };
    let mut o = crate::emit(render(&run, &done, stopped, as_json), &p.out());
    if o.code == 0 && stopped {
        o.code = crate::exit::TIMEOUT;
    }
    o
}

#[cfg(test)]
#[path = "estimate_opt_tests.rs"]
mod tests;
