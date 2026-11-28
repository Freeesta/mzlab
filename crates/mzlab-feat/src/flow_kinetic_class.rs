//! The text of `table.kinetic_class@1` (`kinetic-class/1`): one class per feature and condition (bell, rising, decreasing, background) and the numbers behind
//! it (Max/T0, Max/blank, treated/dark, tmax, t1/2 with its interval). It reads the shapes of `kinetic::FormBank` (AICc) and the first-order fit of
//! `mzlab_core::kinetics::fit_decay`, and sorts: no row is removed. Bytes in, text out, so `flow run` and the browser module `flowcompare` write the same bytes.

use crate::flow_compare::{load, number, param, sample_rows, Loaded};
use crate::import::strip_mzml;
use crate::kinetic::{choice as best_form, Form, FormBank};
use mzlab_core::budget::sha256_hex;
use mzlab_core::error::{Error, Result};
use mzlab_core::json::Value;
use mzlab_core::jsonb::{floats, int, num, opt, text, write, Obj};
use mzlab_core::kinetics::fit_decay;
use mzlab_core::statref::{noise_pseudocount, RefOpts, FLOOR};

/// Bootstrap resamples and seed of the interval of t1/2 (fixed: the same bytes on every run).
const N_BOOT: usize = 120;
const CLASSES: [&str; 4] = ["bell", "rising", "decreasing", "background"];
const CLASS_RULES: &str = "first that matches: 1 background: max_treated <= pseudocount (below_pseudocount); 2 background: max_blank < factor (blank_level); 3 present at T0 (T0 level > pseudocount and max_t0 < factor): background if the shape is flat, else decreasing; 4 background: treated_dark < factor (dark_level); 5 bell: the treated course peaks inside the series and ends at or below drop x its peak (rise_fall_observed); 6 by shape: rise_fall = bell, formation = rising, decay = decreasing, flat = background (a feature with max_t0 >= factor can only be rise_fall or formation: rises_over_t0); under 3 points rising if max_t0 >= factor, else background";
const ROW_RULE: &str = "the class of the row is the first of bell, rising, decreasing, background among its conditions; a tie takes the larger max_t0, then the first condition";

/// One column of the table: its role (`sample`, `t0`, `blank`, `dark`, ...), its time in minutes and its condition (the series of the samples file).
struct Col {
    role: String,
    time: Option<f64>,
    cond: String,
}

/// What one condition holds: the columns of each role, with the shared controls (no series) where the condition has none of its own.
struct Cond {
    name: String,
    times: Vec<f64>,
    at: Vec<Vec<usize>>,
    no_time: Vec<usize>,
    t0: Vec<usize>,
    blank: Vec<usize>,
    dark: Vec<usize>,
    bank: FormBank,
}

/// The numbers of one feature in one condition.
struct Cell {
    class: &'static str,
    reasons: Vec<&'static str>,
    form: Option<(Form, f64)>,
    /// The shapes were limited to rise and fall or formation because the feature rises over T0 by the factor.
    restricted: bool,
    /// The mean course peaks inside the series and ends at or below `drop` x its peak.
    bell: bool,
    max: f64,
    levels: [Option<f64>; 3],
    ratios: [Option<f64>; 3],
    t_max: Option<f64>,
    t_half: Option<[f64; 3]>,
    series: (Vec<f64>, Vec<f64>, Vec<i64>),
}

fn columns(l: &Loaded, samples: Option<&[u8]>) -> Result<Vec<Col>> {
    let rows = samples.map(|s| sample_rows(l, s)).transpose()?;
    Ok((0..l.names.len())
        .map(|i| {
            let (role, time, cond) = match rows.as_ref().map(|r| r[i].as_ref()) {
                Some(Some(s)) => (s.kind.clone(), s.time_min, s.group.clone()),
                Some(None) => ("other".to_string(), None, String::new()),
                None => {
                    let (r, t) = mzlab_core::samples::role_and_minutes(&l.names[i]);
                    (r.to_string(), t, String::new())
                }
            };
            // a sample at time 0 is a time zero, as everywhere else
            let role = if role == "sample" && time == Some(0.0) { "t0".to_string() } else { role };
            Col { role, time, cond }
        })
        .collect())
}

fn duplicate_names(l: &Loaded) -> Result<()> {
    let low: Vec<String> = l.names.iter().map(|n| n.to_lowercase()).collect();
    match (0..low.len()).find(|&i| low[..i].contains(&low[i])) {
        Some(i) => Err(Error::new("err.compare.duplicate")
            .with("detail", format!("the name '{}' is on two columns (the second is column {})", l.names[i], i + 1))),
        None => Ok(()),
    }
}

/// The conditions in the order of their first injection; a table with no series is one condition with an empty name.
fn conditions(cols: &[Col]) -> Vec<Cond> {
    let mut names: Vec<String> = Vec::new();
    for c in cols.iter().filter(|c| c.role == "sample") {
        if !names.contains(&c.cond) {
            names.push(c.cond.clone());
        }
    }
    let role_cols = |name: &str, role: &str| -> Vec<usize> {
        let own: Vec<usize> = (0..cols.len()).filter(|&i| cols[i].role == role && cols[i].cond == name).collect();
        if own.is_empty() {
            (0..cols.len()).filter(|&i| cols[i].role == role && cols[i].cond.is_empty()).collect()
        } else {
            own
        }
    };
    names
        .into_iter()
        .map(|name| {
            let treated: Vec<usize> = (0..cols.len()).filter(|&i| cols[i].role == "sample" && cols[i].cond == name).collect();
            let mut times: Vec<f64> = treated.iter().filter_map(|&i| cols[i].time).collect();
            crate::sortc::any_by(&mut times, |a, b| a.total_cmp(b));
            times.dedup();
            let at = times.iter().map(|&t| treated.iter().copied().filter(|&i| cols[i].time == Some(t)).collect()).collect();
            let no_time = treated.iter().copied().filter(|&i| cols[i].time.is_none()).collect();
            let t0 = role_cols(&name, "t0");
            let mut series = times.clone();
            if !t0.is_empty() {
                series.insert(0, 0.0);
            }
            Cond { bank: FormBank::new(&series), t0, blank: role_cols(&name, "blank"), dark: role_cols(&name, "dark"), name, times, at, no_time }
        })
        .collect()
}

fn mean_of(a: &[f64], cols: &[usize]) -> f64 {
    cols.iter().map(|&i| a[i]).sum::<f64>() / cols.len() as f64
}

fn level(a: &[f64], cols: &[usize]) -> Option<f64> {
    (!cols.is_empty()).then(|| cols.iter().fold(0.0f64, |m, &i| m.max(a[i])))
}

fn ratio(x: f64, y: Option<f64>, pc: f64) -> Option<f64> {
    y.map(|y| (x + pc) / (y + pc))
}

/// The class of one feature in one condition and why (rules in `CLASS_RULES`).
fn classify(c: &Cell, pc: f64, factor: f64) -> (&'static str, Vec<&'static str>) {
    let [r_t0, r_blank, r_dark] = c.ratios;
    if c.max <= pc {
        return ("background", vec!["below_pseudocount"]);
    }
    if r_blank.is_some_and(|r| r < factor) {
        return ("background", vec!["blank_level"]);
    }
    let form = c.form.map(|f| f.0);
    if c.levels[0].is_some_and(|t| t > pc) && r_t0.is_some_and(|r| r < factor) {
        return if form == Some(Form::Flat) { ("background", vec!["present_at_t0", "flat"]) } else { ("decreasing", vec!["present_at_t0"]) };
    }
    if r_dark.is_some_and(|r| r < factor) {
        return ("background", vec!["dark_level"]);
    }
    if c.bell {
        return ("bell", vec!["rise_fall_observed"]);
    }
    let (class, why) = match form {
        Some(Form::Bateman) => ("bell", "rise_fall"),
        Some(Form::Formation) => ("rising", "formation"),
        Some(Form::Decreasing) => ("decreasing", "decay"),
        Some(Form::Flat) => ("background", "flat"),
        None if r_t0.is_some_and(|r| r >= factor) => ("rising", "few_points"),
        None => ("background", "few_points"),
    };
    (class, if c.restricted { vec![why, "rises_over_t0"] } else { vec![why] })
}

/// A course that peaks inside the series and ends at or below `drop` x its peak (the `rises_falls` rule of `statref::shape`, which needs 3 points).
fn is_bell(y: &[f64], drop: f64, pc: f64) -> bool {
    let top = y.iter().copied().fold(0.0f64, f64::max);
    let m = y.iter().position(|&v| v == top).unwrap_or(0);
    y.len() >= 3 && top > pc && m > 0 && m + 1 < y.len() && y[y.len() - 1] <= drop * top
}

/// Half-life (min) of the first-order fall and its 95 % interval, from the points after `from` (`fit_decay`): [t1/2, low, high], each null when not finite.
fn half_life(t: &[f64], y: &[f64], from: usize) -> Option<[f64; 3]> {
    if t.len() < from + 3 {
        return None;
    }
    let d = fit_decay(&t[from..], &y[from..], N_BOOT, 0);
    let get = |v: &Value, k: &str| v.get(k).and_then(Value::f64).unwrap_or(f64::NAN);
    let ln2 = std::f64::consts::LN_2;
    let ci = d.get("k_ci").map(Value::arr).unwrap_or(&[]);
    let k = |i: usize| ci.get(i).and_then(Value::f64).unwrap_or(f64::NAN);
    Some([get(&d, "half_life"), ln2 / k(1), ln2 / k(0)])
}

fn cell(a: &[f64], c: &Cond, pc: f64, factor: f64, drop: f64) -> Cell {
    let y: Vec<f64> = c.at.iter().map(|cols| mean_of(a, cols)).collect();
    let n: Vec<i64> = c.at.iter().map(|cols| cols.len() as i64).collect();
    let max = y.iter().copied().fold(0.0f64, f64::max);
    let t_max = (max > pc).then(|| c.times[y.iter().position(|&v| v == max).unwrap_or(0)]);
    let levels = [level(a, &c.t0), level(a, &c.blank), level(a, &c.dark)];
    // the series of the shapes: the mean of the T0 files at time 0, then the replicate mean of every timed treated file
    let (mut times, mut series, mut reps) = (c.times.clone(), y.clone(), n.clone());
    if !c.t0.is_empty() {
        times.insert(0, 0.0);
        series.insert(0, mean_of(a, &c.t0));
        reps.insert(0, c.t0.len() as i64);
    }
    let mut cl = Cell {
        class: "background",
        reasons: Vec::new(),
        form: None,
        restricted: false,
        bell: is_bell(&y, drop, pc),
        max,
        levels,
        ratios: levels.map(|l| ratio(max, l, pc)),
        t_max,
        t_half: None,
        series: (times, series, reps),
    };
    if max > pc && cl.ratios[1].is_none_or(|r| r >= factor) {
        let mut fits = c.bank.fit(&cl.series.1);
        let all = best_form(&fits);
        // a feature that rises over T0 by the factor cannot be flat or a decay: only rise and fall or formation compete
        if cl.ratios[0].is_some_and(|r| r >= factor) {
            fits.retain(|f| matches!(f.form, Form::Bateman | Form::Formation));
        }
        cl.form = best_form(&fits);
        cl.restricted = cl.form.map(|f| f.0) != all.map(|f| f.0);
    }
    (cl.class, cl.reasons) = classify(&cl, pc, factor);
    cl.t_half = match cl.class {
        "decreasing" => half_life(&cl.series.0, &cl.series.1, 0),
        "bell" => cl.series.1.iter().position(|&v| v == cl.series.1.iter().copied().fold(0.0f64, f64::max)).and_then(|p| half_life(&cl.series.0, &cl.series.1, p)),
        _ => None,
    };
    cl
}

fn cell_json(name: &str, c: &Cell) -> Value {
    let ci = c.t_half.map_or(Value::Null, |h| floats(&[h[1], h[2]]));
    Obj::new()
        .put("condition", text(name))
        .put("class", text(c.class))
        .put("reasons", Value::Arr(c.reasons.iter().map(|r| text(r)).collect()))
        .put("form", c.form.map_or(Value::Null, |f| text(f.0.name())))
        .put("form_gap", c.form.map_or(Value::Null, |f| num(f.1)))
        .n("max_treated", c.max)
        .put("t0_level", opt(c.levels[0]))
        .put("blank_level", opt(c.levels[1]))
        .put("dark_level", opt(c.levels[2]))
        .put("max_t0", opt(c.ratios[0]))
        .put("max_blank", opt(c.ratios[1]))
        .put("treated_dark", opt(c.ratios[2]))
        .put("t_max_min", opt(c.t_max))
        .put("t_half_min", opt(c.t_half.map(|h| h[0])))
        .put("t_half_ci", ci)
        .put("times", floats(&c.series.0))
        .put("mean", floats(&c.series.1))
        .put("n", Value::Arr(c.series.2.iter().map(|&k| int(k)).collect()))
        .done()
}

/// The cell that gives the class of the row (`ROW_RULE`).
fn pick(cells: &[Cell]) -> usize {
    let rank = |c: &Cell| CLASSES.iter().position(|k| *k == c.class).unwrap_or(3);
    (1..cells.len()).fold(0, |b, i| {
        let (x, y) = (&cells[i], &cells[b]);
        let better = rank(x) < rank(y) || (rank(x) == rank(y) && x.ratios[0].unwrap_or(0.0) > y.ratios[0].unwrap_or(0.0));
        if better { i } else { b }
    })
}

fn names_of(l: &Loaded, cols: &[usize]) -> Value {
    Value::Arr(cols.iter().map(|&i| text(&l.names[i])).collect())
}

fn condition_json(l: &Loaded, c: &Cond, counts: [i64; 4]) -> Value {
    let treated: Vec<usize> = c.at.iter().flatten().copied().collect();
    let n = Value::Arr(c.at.iter().map(|x| int(x.len() as i64)).collect());
    let cnt = CLASSES.iter().zip(counts).fold(Obj::new(), |o, (k, v)| o.put(k, int(v))).done();
    Obj::new()
        .put("name", text(&c.name))
        .put("times", floats(&c.times))
        .put("n_per_time", n)
        .put("treated", names_of(l, &treated))
        .put("ignored_no_time", names_of(l, &c.no_time))
        .put("t0", names_of(l, &c.t0))
        .put("blank", names_of(l, &c.blank))
        .put("dark", names_of(l, &c.dark))
        .put("counts", cnt)
        .done()
}

fn choice(key: &str, value: Value, reason: &str) -> Value {
    Obj::new().put("key", text(key)).put("value", value).put("reason", text(reason)).done()
}

struct Opts {
    quantity: String,
    factor: f64,
    floor: f64,
    pseudo: Option<f64>,
    drop: f64,
}

fn opts_of(params: &[(String, Value)]) -> Result<Opts> {
    let o = Opts {
        quantity: param(params, "quantity").and_then(Value::str).unwrap_or("area").to_string(),
        factor: number(params, "factor").unwrap_or(3.0),
        floor: number(params, "floor").unwrap_or(FLOOR),
        pseudo: number(params, "pseudocount"),
        drop: number(params, "drop").unwrap_or(RefOpts::default().drop),
    };
    let bad = o.quantity != "area" && o.quantity != "height"
        || o.factor.is_nan() || o.factor <= 0.0 || o.floor.is_nan() || o.floor < 0.0
        || o.pseudo.is_some_and(|p| p.is_nan() || p < 0.0)
        || !(0.0..=1.0).contains(&o.drop);
    if bad {
        return Err(Error::new("err.compare.param")
            .with("detail", "quantity must be area or height, the factor > 0, the floor and the pseudocount >= 0, the drop between 0 and 1"));
    }
    Ok(o)
}

/// The `kinetic-class/1` text of `table` (named `name`) under `params`; `samples` is an optional `samples/1` document (roles, times and series of the files).
pub fn kinetic_class_text(params: &[(String, Value)], name: &str, table: &[u8], samples: Option<&[u8]>) -> Result<String> {
    let o = opts_of(params)?;
    let l = load(table, name, &o.quantity)?;
    duplicate_names(&l)?;
    let cols = columns(&l, samples)?;
    let conds = conditions(&cols);
    if conds.is_empty() {
        return Err(Error::new("err.kinclass.noTreated").with("detail", "no column is a treated sample: give a samples file or names with a time"));
    }
    let of_role = |role: &str| -> Vec<usize> { (0..cols.len()).filter(|&i| cols[i].role == role).collect() };
    let values = |cs: &[usize]| l.matrix.iter().flat_map(|r| cs.iter().map(move |&i| r[i])).collect::<Vec<f64>>();
    let (pc, origin) = match o.pseudo {
        Some(p) => (p, "given"),
        None => noise_pseudocount(values(&of_role("blank")), values(&of_role("t0")), o.floor),
    };
    let mut counts = vec![[0i64; 4]; conds.len()];
    let mut totals = [0i64; 4];
    let mut rows = Vec::with_capacity(l.matrix.len());
    for (f, a) in l.matrix.iter().enumerate() {
        let cells: Vec<Cell> = conds.iter().map(|c| cell(a, c, pc, o.factor, o.drop)).collect();
        let at = |c: &Cell| CLASSES.iter().position(|k| *k == c.class).unwrap_or(3);
        cells.iter().enumerate().for_each(|(i, c)| counts[i][at(c)] += 1);
        let top = pick(&cells);
        totals[at(&cells[top])] += 1;
        let c = &cells[top];
        let by: Vec<Value> = conds.iter().zip(&cells).map(|(k, c)| cell_json(&k.name, c)).collect();
        rows.push(
            Obj::new()
                .put("id", text(&l.ids[f]))
                .n("mz", l.mz[f])
                .n("rt_min", l.rt[f])
                .put("class", text(c.class))
                .put("condition", text(&conds[top].name))
                .put("max_t0", opt(c.ratios[0]))
                .put("max_blank", opt(c.ratios[1]))
                .put("treated_dark", opt(c.ratios[2]))
                .put("t_max_min", opt(c.t_max))
                .put("t_half_min", opt(c.t_half.map(|h| h[0])))
                .put("t_half_ci", c.t_half.map_or(Value::Null, |h| floats(&[h[1], h[2]])))
                .put("by_condition", Value::Arr(by))
                .done(),
        );
    }
    Ok(write(&report(&o, &l, name, table, (pc, origin), &conds, &counts, totals, rows)))
}

#[allow(clippy::too_many_arguments)]
fn report(o: &Opts, l: &Loaded, name: &str, table: &[u8], pc: (f64, &str), conds: &[Cond], counts: &[[i64; 4]], totals: [i64; 4], rows: Vec<Value>) -> Value {
    let params = Obj::new()
        .put("quantity", text(&o.quantity))
        .n("factor", o.factor)
        .n("pseudocount", pc.0)
        .put("pseudocount_origin", text(pc.1))
        .n("floor", o.floor)
        .n("drop", o.drop)
        .i("n_boot", N_BOOT as i64)
        .done();
    let mut choices = Vec::new();
    for (key, set, v, why) in [
        ("quantity", o.quantity != "area", text("area"), "area unless quantity says height"),
        ("factor", o.factor != 3.0, num(3.0), "the factor of table.compare: the ratio a feature must reach against T0, the blank and the dark control"),
        ("floor", o.floor != FLOOR, num(FLOOR), "smallest estimated pseudocount, in the unit of the quantity"),
        ("drop", o.drop != RefOpts::default().drop, num(RefOpts::default().drop), "the fall of a rise and fall of table.compare: the end at or below this fraction of the peak"),
    ] {
        if !set {
            choices.push(choice(key, v, &format!("default; {why}")));
        }
    }
    choices.push(choice("pseudocount", num(pc.0), match pc.1 {
        "given" => "given with pseudocount",
        "blanks" => "3 x the median of the positive values of the blank columns, not below the floor",
        "reference" => "no positive blank value: 3 x the median of the positive values of the T0 columns, not below the floor",
        _ => "no positive blank or T0 value: the floor",
    }));
    choices.push(choice("level_statistic", text("max"), "default; a control level is the maximum of its columns, as in table.compare; a treated point is the mean of its replicates"));
    choices.push(choice("class_rules", text(CLASS_RULES), "fixed rules; the shape is the AICc best of formation, rise_fall, flat and decay; nothing is removed"));
    choices.push(choice("row_class", text(ROW_RULE), "fixed rule"));
    let cnt = CLASSES.iter().zip(totals).fold(Obj::new(), |o, (k, v)| o.put(k, int(v))).done();
    let conditions = conds.iter().zip(counts).map(|(c, k)| condition_json(l, c, *k)).collect();
    Obj::new()
        .put("schema", text("kinetic-class/1"))
        .put("table", Obj::new().put("name", text(&strip_mzml(name))).put("sha256", text(&sha256_hex(table))).i("rows", l.ids.len() as i64).i("files", l.names.len() as i64).done())
        .put("params", params)
        .put("choices", Value::Arr(choices))
        .put("conditions", Value::Arr(conditions))
        .put("counts", cnt)
        .put("rows", Value::Arr(rows))
        .done()
}
