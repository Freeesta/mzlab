//! `kin-series/1`: the kinetics slot of the feature view for one row. Per condition and time the area and the height of every replicate, each normalised to the
//! row maximum of its own measure, with the mean, the sample SD and n of the measured replicates and a state per point. Facts only: an `absent` replicate is a point at 0, a
//! `na` one (the file does not cover the window) has no number; every automatic choice is listed in `decisions`. The same bytes on the site, in the app and from the CLI.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::Out;

use crate::aligned::{no_peak, Aligned, CELL_FILLED, CELL_NA, CELL_TARGETED};
use crate::norm::measured;
use crate::samples::Sample;
use crate::sortc::SortC;

pub const SCHEMA: &str = "kin-series/1";

/// The decisions that every `kin-series/1` records, in the words of the output (nothing is hidden: the user can see how a number was made).
const DECISIONS: [&str; 5] = [
    "points: the files of kind sample, dark and t0, one condition per group (the kind when the group is empty), one point per distinct time",
    "state of a replicate: detected, forced (targeted pass), filled (gap filling), absent (window covered, no peak: a point at 0), na (file does not cover the window: no point)",
    "mean and sd: over the replicates that have a number (detected, forced, filled); an absent replicate is drawn but not averaged; sd is the sample sd (n-1), null for n below 2",
    "norm: area and height are each divided by the largest value of that measure over every replicate of the row, so the largest point is 1",
    "a time is a point only when a file of the condition has it; a file without a time is left out and listed in skipped",
];

fn word(state: u8, number: bool) -> &'static str {
    match state {
        CELL_NA => "na",
        s if no_peak(s) || !number => "absent",
        CELL_TARGETED => "forced",
        CELL_FILLED => "filled",
        _ => "detected",
    }
}

/// One replicate: its file, state, area and height (`None` without a peak).
struct Rep<'a> {
    file: &'a Sample,
    state: &'static str,
    area: Option<f64>,
    height: Option<f64>,
}

struct Point<'a> {
    t: f64,
    reps: Vec<Rep<'a>>,
}

fn mean_sd(v: &[f64]) -> (Option<f64>, Option<f64>) {
    if v.is_empty() {
        return (None, None);
    }
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let sd =
        (v.len() >= 2).then(|| (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt());
    (Some(m), sd)
}

/// The value of a replicate scaled by `max` (an absent one is 0, a `na` one has none).
fn scaled(r: &Rep, v: Option<f64>, max: f64) -> Option<f64> {
    match r.state {
        "na" => None,
        "absent" => Some(0.0),
        _ => v.map(|x| x / max),
    }
}

fn opt(o: &mut Out, v: Option<f64>) {
    o.opt(v.filter(|x| x.is_finite()));
}

/// The summary of one measure at one time: n, mean and sd of the measured replicates (raw and normalised) and the state of the point.
fn summary(o: &mut Out, p: &Point, pick: impl Fn(&Rep) -> Option<f64>, max: f64) {
    let v: Vec<f64> = p.reps.iter().filter_map(&pick).collect();
    let (m, sd) = mean_sd(&v);
    let state = if !v.is_empty() {
        p.reps
            .iter()
            .find(|r| pick(r).is_some())
            .map_or("detected", |r| r.state)
    } else if p.reps.iter().any(|r| r.state == "absent") {
        "absent"
    } else {
        "na"
    };
    o.raw("{\"n\":").int(v.len() as i64).raw(",\"mean\":");
    opt(o, m);
    o.raw(",\"sd\":");
    opt(o, sd);
    o.raw(",\"mean_norm\":");
    opt(
        o,
        if state == "absent" {
            Some(0.0)
        } else {
            m.map(|x| x / max)
        },
    );
    o.raw(",\"sd_norm\":");
    opt(o, sd.map(|x| x / max));
    o.raw(",\"state\":").str(state).raw("}");
}

fn max_of(conds: &Conds, pick: impl Fn(&Rep) -> Option<f64>) -> f64 {
    conds
        .iter()
        .flat_map(|c| c.2.iter().flat_map(|p| p.reps.iter().filter_map(&pick)))
        .fold(0.0, f64::max)
}

/// The replicates of one point: file, state, raw and normalised area and height.
fn reps_json(o: &mut Out, p: &Point, (ma, mh): (f64, f64)) {
    for (q, x) in p.reps.iter().enumerate() {
        o.raw(if q > 0 { ",{\"file\":" } else { "{\"file\":" })
            .str(&x.file.file)
            .raw(",\"state\":")
            .str(x.state);
        o.raw(",\"area\":");
        opt(o, x.area);
        o.raw(",\"height\":");
        opt(o, x.height);
        o.raw(",\"area_norm\":");
        opt(o, scaled(x, x.area, ma));
        o.raw(",\"height_norm\":");
        opt(o, scaled(x, x.height, mh));
        o.raw("}");
    }
}

type Conds<'a> = Vec<(String, &'static str, Vec<Point<'a>>)>;

/// The conditions with their points in time order, and the files of those kinds that have no time.
fn collect<'a>(t: &Aligned, s: &'a [Sample], r: usize) -> (Conds<'a>, Vec<&'a Sample>) {
    let (mut conds, mut skipped): (Conds, Vec<&Sample>) = (Vec::new(), Vec::new());
    for (k, x) in s.iter().enumerate() {
        let kind = match x.kind.as_str() {
            "sample" => "sample",
            "dark" => "dark",
            "t0" => "t0",
            _ => continue,
        };
        let Some(m) = x.time_min.filter(|m| m.is_finite()) else {
            skipped.push(x);
            continue;
        };
        let c = t.cell(r, k);
        let a = measured(t, r, k);
        let h = f64::from(t.height[c]);
        let rep = Rep {
            file: x,
            state: word(t.state[c], a.is_some()),
            area: a,
            height: a.and(Some(h).filter(|h| h.is_finite() && *h > 0.0)),
        };
        let name = if x.group.is_empty() {
            kind.to_string()
        } else {
            x.group.clone()
        };
        let ci = conds.iter().position(|c| c.0 == name).unwrap_or_else(|| {
            conds.push((name, kind, Vec::new()));
            conds.len() - 1
        });
        let pts = &mut conds[ci].2;
        match pts.iter().position(|p| p.t == m) {
            Some(i) => pts[i].reps.push(rep),
            None => pts.push(Point {
                t: m,
                reps: vec![rep],
            }),
        }
    }
    for c in &mut conds {
        c.2.sortc_by(|a, b| a.t.total_cmp(&b.t));
    }
    (conds, skipped)
}

/// The `kin-series/1` of the row with `id` (`output` names the table, empty for none).
pub fn kin_series(t: &Aligned, s: &[Sample], id: u32, output: &str) -> Result<String> {
    if s.len() != t.n_files {
        return Err(Error::new("error.badView"));
    }
    let r = t
        .row_of_id(id)
        .ok_or_else(|| Error::new("error.rowNotFound").with("id", id))?;
    let (conds, skipped) = collect(t, s, r);
    let (ma, mh) = (max_of(&conds, |r| r.area), max_of(&conds, |r| r.height));
    let (ma, mh) = (
        if ma > 0.0 { ma } else { 1.0 },
        if mh > 0.0 { mh } else { 1.0 },
    );
    let mut o = Out::default();
    o.raw("{\"schema\":")
        .str(SCHEMA)
        .raw(",\"id\":")
        .int(i64::from(id));
    o.raw(",\"mz\":")
        .num(t.mz[r])
        .raw(",\"rt\":")
        .num(t.rt[r])
        .raw(",\"output\":");
    if output.is_empty() {
        o.raw("null");
    } else {
        o.str(output);
    }
    o.raw(",\"norm\":{\"basis\":\"row_max\",\"area\":")
        .num(ma)
        .raw(",\"height\":")
        .num(mh);
    o.raw("},\"sd\":\"sample\",\"conditions\":[");
    for (i, (name, kind, pts)) in conds.iter().enumerate() {
        o.raw(if i > 0 {
            ",{\"condition\":"
        } else {
            "{\"condition\":"
        })
        .str(name)
        .raw(",\"kind\":")
        .str(kind)
        .raw(",\"points\":[");
        for (j, p) in pts.iter().enumerate() {
            o.raw(if j > 0 { ",{\"t\":" } else { "{\"t\":" })
                .num(p.t)
                .raw(",\"area\":");
            summary(&mut o, p, |r| r.area, ma);
            o.raw(",\"height\":");
            summary(&mut o, p, |r| r.height, mh);
            o.raw(",\"replicates\":[");
            reps_json(&mut o, p, (ma, mh));
            o.raw("]}");
        }
        o.raw("]}");
    }
    o.raw("],\"skipped\":[");
    for (i, x) in skipped.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).str(&x.file);
    }
    o.raw("],\"decisions\":[");
    for (i, d) in DECISIONS.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).str(d);
    }
    o.raw("]}");
    Ok(o.0)
}
