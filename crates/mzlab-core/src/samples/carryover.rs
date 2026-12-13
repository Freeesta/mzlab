//! Carry-over along the injection order (`carryover/1`, `docs/agenti/carryover.md`): for each ion of an area table and each blank of a `samples/1`,
//! the area left in the blank against the last injection before it that is not a blank, in percent, with the position of the blank after that
//! injection (1, 2, ...). A measure only: no row is removed or changed. The area table is the CSV of `quant targets` (`file,id,area,state`) or of the
//! manual integrations (`sample`/`file`, `channel` and `label`, `area`); the CLI (`quant carryover`), the app and the site run this one function.

use super::csv::detect;
use super::csv_fields::records;
use super::order::{base, stem};
use super::{from_value, Sample};
use crate::error::{Error, Result};
use crate::json::{parse, round, Out, Value};
use std::collections::{HashMap, HashSet};

pub const SCHEMA: &str = "carryover/1";
/// The CSV header written by `Report::csv`.
pub const CSV_HEAD: &str = "id,blank,blank_kind,position,previous,previous_area,previous_state,blank_area,blank_state,carryover_pct,reason,flag\n";

/// One cell of the area table: the area (none when the row has no peak) and its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub area: Option<f64>,
    pub state: String,
}

/// One ion in one blank.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub blank: String,
    pub blank_kind: Option<String>,
    /// 1 for the first blank after an injection, 2 for the next one, ...
    pub position: u32,
    /// The last injection before the blank that is not a blank (none before the first one).
    pub previous: Option<String>,
    pub prev: Option<Area>,
    pub blk: Option<Area>,
    /// Blank area / previous area x 100, 2 decimals; none when one of them has no number.
    pub percent: Option<f64>,
    /// `measured`, `no_previous`, `not_in_table`, `previous_absent`, `previous_zero` or `blank_absent`.
    pub reason: &'static str,
}

/// The whole answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// `injection_order` when every sample has one, else `document` (the order of the samples in the document).
    pub order_source: &'static str,
    pub threshold: Option<f64>,
    pub ids: Vec<String>,
    pub rows: Vec<Row>,
    /// Blank, position and previous injection, even when no ions were measured.
    pub blanks: Vec<(String, u32, Option<String>)>,
    /// Files of the table that no sample names (their rows are not read).
    pub unmatched: Vec<String>,
    /// Rows of the table whose file and ion came before (the first one is kept).
    pub duplicates: usize,
}

/// The area table: ions in the order they first appear, and the cells by (file of the table, ion).
#[derive(Default)]
struct Table {
    ids: Vec<String>,
    fileof: Vec<Option<usize>>,
    unmatched: Vec<String>,
    cells: HashMap<(usize, usize), Area>,
    duplicates: usize,
}

fn bad_table(what: &str) -> Error {
    Error::new("err.carryover.table").with("detail", what)
}

/// Reads the area table (`,`, `;` or tab).
fn read_table(text: &str, order: &[&Sample]) -> Result<Table> {
    let recs = records(text, detect(text))?;
    let mut it = recs
        .iter()
        .filter(|r| r.iter().any(|(c, _)| !c.trim().is_empty()));
    let head: Vec<String> = it
        .next()
        .ok_or_else(|| bad_table("empty"))?
        .iter()
        .map(|(c, _)| c.trim().to_ascii_lowercase())
        .collect();
    let col = |n: &str| head.iter().position(|h| h == n);
    let area = col("area").ok_or_else(|| bad_table("no area column"))?;
    let (file, sample, state) = (col("file"), col("sample"), col("state"));
    if file.is_none() && sample.is_none() {
        return Err(bad_table("no file or sample column"));
    }
    let (id, channel, label) = (col("id"), col("channel"), col("label"));
    if id.is_none() && channel.is_none() && label.is_none() {
        return Err(bad_table("no id, channel or label column"));
    }
    let (mut files, mut file_ids, mut rows) = (Vec::new(), HashMap::new(), Vec::new());
    let (start, end) = (col("start_min"), col("end_min"));
    let (sub, origin, panel) = (col("sub_sample"), col("origin"), col("panel"));
    for r in it {
        let cell = |i: Option<usize>| i.and_then(|i| r.get(i)).map_or("", |(c, _)| c.trim());
        if cell(sample) == "sum" {
            continue; // the sum rows of the manual integrations
        }
        let f = match cell(file) {
            "" => cell(sample),
            name => name,
        };
        let ion = if id.is_some() {
            [cell(id), "", ""]
        } else {
            [cell(panel), cell(channel), cell(label)]
        };
        if f.is_empty() || ion.iter().all(|v| v.is_empty()) {
            continue;
        }
        let a = cell(Some(area))
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite());
        let absent = cell(origin) == "no_peak" || matches!(cell(state), "absent" | "no_peak");
        if !absent && !cell(Some(area)).is_empty() && a.is_none() {
            return Err(bad_table("invalid area"));
        }
        let a = if absent { None } else { a };
        let st = match cell(state) {
            _ if absent => "absent".to_string(),
            "" => if a.is_some() { "detected" } else { "absent" }.to_string(),
            s => s.to_string(),
        };
        let name = injection(f, cell(sub));
        let fi = *file_ids.entry(name.clone()).or_insert_with(|| {
            files.push(name);
            files.len() - 1
        });
        rows.push((fi, ion, Area { area: a, state: st }, cell(start), cell(end)));
    }
    let mut t = Table::default();
    (t.fileof, t.unmatched) = match_files(order, &files);
    let manual = id
        .is_none()
        .then(|| [panel, channel, label].map(|c| c.is_some()));
    index_cells(&mut t, rows, manual)?;
    Ok(t)
}

type Input<'a> = (usize, [&'a str; 3], Area, &'a str, &'a str);

// Only repeated windows in matched injections need bounds. Single peaks may shift between files.
fn index_cells(t: &mut Table, rows: Vec<Input<'_>>, manual: Option<[bool; 3]>) -> Result<()> {
    let matched: HashSet<_> = t.fileof.iter().flatten().copied().collect();
    let mut seen = HashSet::new();
    let repeated: HashSet<_> = rows
        .iter()
        .filter_map(|&(fi, ion, _, _, _)| {
            (manual.is_some() && matched.contains(&fi) && !seen.insert((fi, ion))).then_some(ion)
        })
        .collect();
    let mut ids = HashMap::new();
    for (fi, ion, area, start, end) in rows {
        let bounds = if repeated.contains(&ion) {
            if !matched.contains(&fi) {
                continue;
            }
            let (Ok(a), Ok(b)) = (start.parse::<f64>(), end.parse::<f64>()) else {
                return Err(bad_table("repeated windows require start_min and end_min"));
            };
            if !a.is_finite() || !b.is_finite() || a >= b {
                return Err(bad_table("invalid window bounds"));
            }
            format!(" [{a}-{b} min]")
        } else {
            String::new()
        };
        let ii = *ids.entry((ion, bounds)).or_insert_with_key(|(_, suffix)| {
            let name = manual.map_or_else(|| ion[0].to_owned(), |columns| manual_id(ion, columns));
            t.ids.push(name + suffix);
            t.ids.len() - 1
        });
        if !matched.contains(&fi) {
            continue;
        }
        if let std::collections::hash_map::Entry::Vacant(e) = t.cells.entry((fi, ii)) {
            e.insert(area);
        } else if manual.is_none() {
            t.duplicates += 1;
        } else {
            return Err(bad_table("ambiguous integration windows"));
        }
    }
    Ok(())
}

// Escape the separators of the display ID. Keep empty intermediate fields distinct.
fn manual_id(ion: [&str; 3], columns: [bool; 3]) -> String {
    let mut parts: Vec<_> = ion
        .into_iter()
        .zip(columns)
        .filter(|(_, c)| *c)
        .map(|(s, _)| {
            s.replace('\\', "\\\\")
                .replace('/', "\\/")
                .replace('[', "\\[")
        })
        .collect();
    while parts.last().is_some_and(String::is_empty) {
        parts.pop();
    }
    parts.join(" / ")
}

fn injection(file: &str, sub: &str) -> String {
    if sub.is_empty() {
        file.to_owned()
    } else {
        format!("{file}@{sub}")
    }
}

/// For each sample, the file of the table that names it: the same name first, then the same name without the data extensions.
pub(super) fn match_files(
    samples: &[&Sample],
    files: &[String],
) -> (Vec<Option<usize>>, Vec<String>) {
    let mut used = vec![false; files.len()];
    let mut out = vec![None; samples.len()];
    // Resolve file@sub_sample first, even when only its basename or stem matches.
    let plain = samples.iter().all(|s| s.sub.is_empty());
    for pass in (if plain { 3 } else { 0 })..6 {
        let same = |name: &str, sample: &Sample| {
            let a = if pass >= 3 {
                name
            } else if sample.sub.is_empty() {
                return false;
            } else {
                let Some(file) = name
                    .strip_suffix(sample.sub.as_str())
                    .and_then(|v| v.strip_suffix('@'))
                else {
                    return false;
                };
                file
            };
            let b = sample.file.as_str();
            match pass % 3 {
                0 => a == b,
                1 => base(a) == base(b),
                _ => stem(a).eq_ignore_ascii_case(stem(b)),
            }
        };
        for (si, s) in samples.iter().enumerate() {
            if out[si].is_some() {
                continue;
            }
            let mut hits = files
                .iter()
                .enumerate()
                .filter(|(fi, f)| !used[*fi] && same(f, s));
            let Some((fi, file)) = hits.next() else {
                continue;
            };
            // A plain container must be unique even among injections already matched by suffix.
            if hits.next().is_none()
                && !samples
                    .iter()
                    .enumerate()
                    .any(|(i, x)| i != si && same(file, x))
            {
                used[fi] = true;
                out[si] = Some(fi);
            }
        }
    }
    let unmatched = files
        .iter()
        .zip(&used)
        .filter(|(_, u)| !**u)
        .map(|(f, _)| f.clone())
        .collect();
    (out, unmatched)
}

/// The report of `samples` (any order; sorted by `injection_order` when every one has it) and the area table `text`.
pub fn carryover(samples: &[Sample], text: &str, threshold: Option<f64>) -> Result<Report> {
    let mut order: Vec<&Sample> = samples.iter().collect();
    let by_order = !order.is_empty() && order.iter().all(|s| s.order > 0);
    if by_order {
        crate::sortc::slice_by_key(&mut order, |s| s.order);
    }
    let t = read_table(text, &order)?;
    for file in &t.unmatched {
        if let Some(first) = order.iter().find(|s| !s.sub.is_empty() && s.file == *file)
            && order.iter().any(|s| s.file == *file && s.sub != first.sub)
        {
            return Err(bad_table(
                "shared file requires sub_sample or file@sub_sample",
            ));
        }
    }
    let cell = |si: usize, ii: usize| t.fileof[si].and_then(|fi| t.cells.get(&(fi, ii))).cloned();
    let (mut last, mut pos) = (None::<usize>, 0u32);
    let mut blanks = Vec::new();
    let mut rows = Vec::new();
    for (si, s) in order.iter().enumerate() {
        if s.kind != "blank" {
            (last, pos) = (Some(si), 0);
            continue;
        }
        pos += 1;
        blanks.push((si, pos, last));
    }
    let name = |i: usize| injection(&order[i].file, &order[i].sub);
    for (ii, id) in t.ids.iter().enumerate() {
        for &(si, pos, last) in &blanks {
            let (prev, blk) = (last.and_then(|p| cell(p, ii)), cell(si, ii));
            let (percent, reason) = measure(last.is_some(), &prev, &blk);
            rows.push(Row {
                id: id.clone(),
                blank: name(si),
                blank_kind: order[si].blank_kind.clone(),
                position: pos,
                previous: last.map(name),
                prev,
                blk,
                percent,
                reason,
            });
        }
    }
    Ok(Report {
        order_source: if by_order {
            "injection_order"
        } else {
            "document"
        },
        threshold,
        ids: t.ids,
        rows,
        blanks: blanks
            .into_iter()
            .map(|(i, pos, prev)| (name(i), pos, prev.map(name)))
            .collect(),
        unmatched: t.unmatched,
        duplicates: t.duplicates,
    })
}

/// The percent of one blank and why it has none.
fn measure(has_prev: bool, prev: &Option<Area>, blk: &Option<Area>) -> (Option<f64>, &'static str) {
    let (Some(p), Some(b)) = (prev, blk) else {
        return (
            None,
            if has_prev {
                "not_in_table"
            } else {
                "no_previous"
            },
        );
    };
    match (p.area, b.area) {
        (None, _) => (None, "previous_absent"),
        (Some(pa), _) if pa <= 0.0 => (None, "previous_zero"),
        (_, None) => (None, "blank_absent"),
        (Some(pa), Some(ba)) => (Some(round(ba / pa * 100.0, 2)), "measured"),
    }
}

impl Report {
    /// Whether a row is at or over the threshold (none while the threshold is off or the row has no percent).
    pub fn flag(&self, r: &Row) -> Option<bool> {
        self.threshold.map(|t| r.percent.is_some_and(|p| p >= t))
    }

    pub fn json(&self) -> String {
        let mut o = Out::default();
        o.raw("{\"schema\":")
            .str(SCHEMA)
            .raw(",\"order_source\":")
            .str(self.order_source);
        o.raw(",\"params\":{\"threshold_pct\":")
            .opt(self.threshold)
            .raw("},\"ids\":[");
        for (i, id) in self.ids.iter().enumerate() {
            o.raw(if i > 0 { "," } else { "" }).str(id);
        }
        o.raw("],\"rows\":[");
        for (i, r) in self.rows.iter().enumerate() {
            o.raw(if i > 0 { "," } else { "" })
                .raw("{\"id\":")
                .str(&r.id)
                .raw(",\"blank\":")
                .str(&r.blank)
                .raw(",\"blank_kind\":");
            opt_str(&mut o, r.blank_kind.as_deref());
            o.raw(",\"position\":")
                .int(r.position as i64)
                .raw(",\"previous\":");
            opt_str(&mut o, r.previous.as_deref());
            area(&mut o, "previous", &r.prev);
            area(&mut o, "blank", &r.blk);
            o.raw(",\"carryover_pct\":")
                .opt(r.percent)
                .raw(",\"reason\":")
                .str(r.reason);
            if let Some(f) = self.flag(r) {
                o.raw(",\"flag\":").raw(if f { "true" } else { "false" });
            }
            o.raw("}");
        }
        o.raw("],\"unmatched_files\":[");
        for (i, f) in self.unmatched.iter().enumerate() {
            o.raw(if i > 0 { "," } else { "" }).str(f);
        }
        o.raw("],\"duplicates\":")
            .int(self.duplicates as i64)
            .raw("}\n");
        o.0
    }

    /// The rows as CSV (`CSV_HEAD`); a missing value is an empty cell.
    pub fn csv(&self) -> String {
        let mut s = String::from(CSV_HEAD);
        let num = |v: Option<f64>| v.map(|x| format!("{x}")).unwrap_or_default();
        for r in &self.rows {
            let st = |a: &Option<Area>| a.as_ref().map(|a| q(&a.state)).unwrap_or_default();
            let cells = [
                q(&r.id),
                q(&r.blank),
                q(r.blank_kind.as_deref().unwrap_or("")),
                r.position.to_string(),
                q(r.previous.as_deref().unwrap_or("")),
                num(r.prev.as_ref().and_then(|a| a.area)),
                st(&r.prev),
                num(r.blk.as_ref().and_then(|a| a.area)),
                st(&r.blk),
                num(r.percent),
                r.reason.to_string(),
                self.flag(r).map(|f| f.to_string()).unwrap_or_default(),
            ];
            s += &cells.join(",");
            s.push('\n');
        }
        s
    }
}

fn opt_str(o: &mut Out, v: Option<&str>) {
    match v {
        Some(s) => o.str(s),
        None => o.raw("null"),
    };
}

fn area(o: &mut Out, key: &str, a: &Option<Area>) {
    o.raw(",\"")
        .raw(key)
        .raw("_area\":")
        .opt(a.as_ref().and_then(|a| a.area))
        .raw(",\"")
        .raw(key)
        .raw("_state\":");
    opt_str(o, a.as_ref().map(|a| a.state.as_str()));
}

/// A CSV cell, quoted when it holds a comma, a quote or a line break.
fn q(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// The threshold of a request: absent or `null` = off; else a number from 0 to 1000.
pub fn threshold_of(v: Option<&Value>) -> Result<Option<f64>> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Num(x)) if (0.0..=1000.0).contains(x) => Ok(Some(*x)),
        Some(_) => Err(Error::new("err.carryover.param").with("name", "threshold_pct")),
    }
}

/// `api/samples/carryover`: `{"samples": samples/1, "table": "CSV", "threshold_pct"?: N, "format"?: "csv"}` gives `carryover/1`, or with
/// `"format":"csv"` the CSV of `Report::csv` (the download of the page, the default output of `quant carryover`).
pub fn route(input: &str) -> Result<String> {
    let v = parse(input.as_bytes())?;
    let samples = from_value(
        v.get("samples")
            .ok_or_else(|| Error::new("error.badSamples"))?,
    )?;
    let table = v
        .get("table")
        .and_then(|t| t.str())
        .ok_or_else(|| bad_table("no table"))?;
    let r = carryover(&samples, table, threshold_of(v.get("threshold_pct"))?)?;
    Ok(if v.get("format").and_then(|f| f.str()) == Some("csv") {
        r.csv()
    } else {
        r.json()
    })
}
