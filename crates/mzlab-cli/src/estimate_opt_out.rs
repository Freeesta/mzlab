//! The answer of `estimate --optimize`: every trial ranked by its score with its components (`estimate-opt/1` with `--json`, a table otherwise) and the
//! `--set` lines of the best one. The components are those of `estimate_opt_score`; the rank is the order of the score, the earlier trial first on a tie.

use mzlab_core::json::Value;
use mzlab_core::jsonb::{opt, text, write, Obj};

use super::opt::{set_lines, Trial};
use super::opt_score::{score, Parts, Weights};

/// What the run decided besides the trials.
pub(super) struct Run {
    /// The measured floor, minimum height and tolerance (ppm axis only) the grid is around.
    pub center: (f64, f64, Option<f64>),
    pub weights: Weights,
    pub planned: usize,
    /// File name and role of the subset.
    pub subset: Vec<(String, String)>,
    pub rule: &'static str,
}

/// The trials with their score and rank (1 is best), in rank order: (index in the order run, trial, components, relative rows, score).
fn ranked<'a>(
    done: &'a [(Trial, Parts)],
    w: &Weights,
) -> Vec<(usize, &'a Trial, &'a Parts, f64, f64)> {
    let most = done.iter().map(|(_, p)| p.rows).max().unwrap_or(0).max(1) as f64;
    let mut v: Vec<_> = done
        .iter()
        .enumerate()
        .map(|(i, (t, p))| {
            let rel = p.rows as f64 / most;
            (i, t, p, rel, score(p, rel, w))
        })
        .collect();
    v.sort_by(|a, b| b.4.total_cmp(&a.4).then(a.0.cmp(&b.0)));
    v
}

fn r4(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn pct(x: Option<f64>) -> String {
    x.map_or("-".into(), |v| format!("{:.1}", v * 100.0))
}

/// The text or `estimate-opt/1` of the run.
pub(super) fn render(run: &Run, done: &[(Trial, Parts)], stopped: bool, as_json: bool) -> String {
    let rank = ranked(done, &run.weights);
    if as_json {
        return json(run, &rank, done.len(), stopped);
    }
    let mut out = format!(
        "estimate --optimize: {} of {} trials on {} file(s) ({}): ",
        done.len(),
        run.planned,
        run.subset.len(),
        run.rule
    );
    out += &run
        .subset
        .iter()
        .map(|(n, r)| format!("{n} [{r}]"))
        .collect::<Vec<_>>()
        .join(", ");
    out += &format!(
        "\nmeasured: floor {} min_height {}{}\nweights: {}\nrank  rows  shape%  iso%  blank%  qc_cv%  score   trial\n",
        run.center.0,
        run.center.1,
        run.center.2.map_or(String::new(), |p| format!(" ppm {p}")),
        run.weights.list().iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ")
    );
    for (k, (_, t, p, _, s)) in rank.iter().enumerate() {
        out += &format!(
            "{:<5} {:<5} {:<7} {:<5} {:<7} {:<7} {:<7.3} {}\n",
            k + 1,
            p.rows,
            pct(Some(p.shape)),
            pct(Some(p.iso)),
            pct(p.blank),
            p.cv.map_or("-".into(), |c| format!("{c:.1}")),
            s,
            t.label
        );
    }
    if let Some((_, t, ..)) = rank.first() {
        out += "\nbest trial would set (pass with --set; nothing is applied):\n";
        out += &set_lines(t)
            .iter()
            .map(|l| format!("--set {l}\n"))
            .collect::<String>();
    }
    if stopped {
        out += &format!(
            "\nstopped by --budget: {} of {} trials done\n",
            done.len(),
            run.planned
        );
    }
    out
}

type Ranked<'a> = (usize, &'a Trial, &'a Parts, f64, f64);

/// One ranked trial as a member of `trials`.
fn trial_json(k: usize, (i, t, p, rel, s): &Ranked) -> Value {
    let params = Obj::new()
        .n("floor", t.floor)
        .n("min_height", t.min_height)
        .n("min_points", f64::from(t.min_points))
        .put("ppm", opt(t.ppm))
        .done();
    let parts = Obj::new()
        .n("rows_rel", r4(*rel))
        .n("shape", r4(p.shape))
        .n("iso", r4(p.iso))
        .put("blank", opt(p.blank.map(r4)))
        .put("qc_cv", opt(p.cv.map(r4)))
        .done();
    Obj::new()
        .i("rank", k as i64 + 1)
        .i("trial", *i as i64 + 1)
        .put("label", text(&t.label))
        .put("params", params)
        .i("rows", p.rows as i64)
        .put("components", parts)
        .n("score", r4(*s))
        .done()
}

fn json(run: &Run, rank: &[Ranked], done: usize, stopped: bool) -> String {
    let trials = rank
        .iter()
        .enumerate()
        .map(|(k, r)| trial_json(k, r))
        .collect();
    let files = run
        .subset
        .iter()
        .map(|(n, r)| Obj::new().put("file", text(n)).put("role", text(r)).done())
        .collect();
    let weights = run
        .weights
        .list()
        .iter()
        .fold(Obj::new(), |o, (k, v)| o.n(k, *v))
        .done();
    let center = Obj::new()
        .n("floor", run.center.0)
        .n("min_height", run.center.1)
        .put("ppm", opt(run.center.2))
        .done();
    let best = rank.first().map_or(Value::Null, |(i, t, ..)| {
        Obj::new()
            .i("trial", *i as i64 + 1)
            .put(
                "set",
                Value::Arr(
                    set_lines(t)
                        .iter()
                        .map(|l| text(&format!("--set {l}")))
                        .collect(),
                ),
            )
            .done()
    });
    let doc = Obj::new()
        .put("schema", text("estimate-opt/1"))
        .put(
            "subset",
            Obj::new()
                .put("rule", text(run.rule))
                .put("files", Value::Arr(files))
                .done(),
        )
        .put("measured", center)
        .put("weights", weights)
        .i("planned", run.planned as i64)
        .i("done", done as i64)
        .put("trials", Value::Arr(trials))
        .put("best", best)
        .b("stopped", stopped)
        .done();
    super::with_citation(&write(&doc))
}
