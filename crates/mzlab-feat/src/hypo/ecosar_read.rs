//! The `ecosar/1` answer: per structure the lowest acute and the lowest chronic concentration of a result file (a choice the output states in `basis`, with every
//! endpoint row kept under `endpoints`), each marked as a prediction with a provenance text; with a table, the three columns of `ecosar_io::COLUMNS` are added
//! to its rows (matched on the ID column) and the table is written back as comma-separated text.

use super::biot::{col, records};
use super::ecosar_io::{csv_line, kind, read_csv, Endpoint, Parsed, COLUMNS, FORMAT};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::Out;

/// The lowest value of a kind with the endpoint that gave it.
fn lowest(rows: &[Endpoint], acute: bool) -> Option<(f64, String)> {
    let mut best: Option<&Endpoint> = None;
    for e in rows.iter().filter(|e| kind(e) == Some(acute)) {
        if best.is_none_or(|b| e.mg_l < b.mg_l) {
            best = Some(e);
        }
    }
    best.map(|e| {
        let mut basis = format!("{} {}", e.organism, e.endpoint);
        if !e.duration.is_empty() {
            basis += &format!(" {}", e.duration);
        }
        if !e.class.is_empty() {
            basis += &format!(", {}", e.class);
        }
        (e.mg_l, basis)
    })
}

/// «ECOSAR; QSAR prediction, not a measurement; acute=..; chronic=..; lowest of the rows read».
fn provenance(acute: &Option<(f64, String)>, chronic: &Option<(f64, String)>) -> String {
    let part = |n: &str, v: &Option<(f64, String)>| {
        v.as_ref()
            .map_or(format!("{n}=none"), |(_, b)| format!("{n}={b}"))
    };
    format!(
        "ECOSAR; QSAR prediction, not a measurement; {}; {}; lowest of the rows read",
        part("acute", acute),
        part("chronic", chronic)
    )
}

fn num(v: &Option<(f64, String)>) -> String {
    v.as_ref()
        .map_or(String::new(), |(x, _)| Out::default().num(*x).0.clone())
}

struct Summary {
    id: String,
    acute: Option<(f64, String)>,
    chronic: Option<(f64, String)>,
}

/// The table with the three columns added, and the result IDs that matched no row.
fn join(table: &str, id: Option<&str>, sums: &[Summary]) -> Result<(String, Vec<String>)> {
    let recs = records(table);
    let Some((_, head)) = recs.first() else {
        return Err(Error::new("error.ecosar.empty"));
    };
    let norm = |s: &str| {
        s.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let ic = match id {
        Some(n) => head.iter().position(|h| norm(h) == norm(n)),
        None => col(head, super::ecosar_io::ID_NAMES),
    };
    let Some(ic) = ic else {
        return Err(Error::new("error.ecosar.table_id"));
    };
    if head.iter().any(|h| COLUMNS.contains(&h.trim())) {
        return Err(Error::new("error.ecosar.exists"));
    }
    let mut out = csv_line(
        &head
            .iter()
            .cloned()
            .chain(COLUMNS.map(String::from))
            .collect::<Vec<_>>(),
    );
    let mut matched = Vec::new();
    for (_, f) in &recs[1..] {
        let mut row = f.clone();
        row.resize(head.len(), String::new());
        let name = row[ic].trim().to_string();
        let s = sums.iter().find(|s| s.id == name);
        if s.is_some() {
            matched.push(name);
        }
        row.push(s.map_or(String::new(), |s| num(&s.acute)));
        row.push(s.map_or(String::new(), |s| num(&s.chronic)));
        row.push(s.map_or(String::new(), |s| provenance(&s.acute, &s.chronic)));
        out += &csv_line(&row);
    }
    let unmatched = sums
        .iter()
        .filter(|s| !matched.contains(&s.id))
        .map(|s| s.id.clone())
        .collect();
    Ok((out, unmatched))
}

fn val(o: &mut Out, v: &Option<(f64, String)>) {
    match v {
        Some((x, _)) => o.num(*x),
        None => o.raw("null"),
    };
}

fn basis(o: &mut Out, v: &Option<(f64, String)>) {
    match v {
        Some((_, b)) => o.str(b),
        None => o.raw("null"),
    };
}

/// One structure of `ecosar/1`: its columns, provenance and every endpoint row.
fn structure_json(o: &mut Out, s: &Summary, eps: &[Endpoint]) {
    o.raw("{\"id\":").str(&s.id).raw(",\"acute_mg_l\":");
    val(o, &s.acute);
    o.raw(",\"chronic_mg_l\":");
    val(o, &s.chronic);
    o.raw(",\"acute_basis\":");
    basis(o, &s.acute);
    o.raw(",\"chronic_basis\":");
    basis(o, &s.chronic);
    o.raw(",\"provenance\":")
        .str(&provenance(&s.acute, &s.chronic))
        .raw(",\"endpoints\":[");
    for (j, e) in eps.iter().enumerate() {
        if j > 0 {
            o.raw(",");
        }
        o.raw("{\"line\":")
            .int(e.line as i64)
            .raw(",\"organism\":")
            .str(&e.organism)
            .raw(",\"duration\":")
            .str(&e.duration)
            .raw(",\"endpoint\":")
            .str(&e.endpoint)
            .raw(",\"class\":")
            .str(&e.class)
            .raw(",\"mg_l\":")
            .num(e.mg_l)
            .raw(",\"used\":")
            .raw(if kind(e).is_some() { "true" } else { "false" })
            .raw("}");
    }
    o.raw("]}");
}

pub(super) fn read_json(csv: &str, table: Option<&str>, id: Option<&str>) -> Result<String> {
    let Parsed {
        rows,
        skipped,
        structures,
    } = read_csv(csv)?;
    let sums: Vec<Summary> = structures
        .iter()
        .map(|(n, e)| Summary {
            id: n.clone(),
            acute: lowest(e, true),
            chronic: lowest(e, false),
        })
        .collect();
    let mut o = Out::default();
    o.raw("{\"format\":")
        .str(FORMAT)
        .raw(",\"source\":\"ECOSAR\",\"kind\":\"prediction\",\"rows\":")
        .int(rows as i64)
        .raw(",\"skipped\":[");
    for (i, (line, why)) in skipped.iter().enumerate() {
        if i > 0 {
            o.raw(",");
        }
        o.raw("{\"line\":")
            .int(*line as i64)
            .raw(",\"reason\":")
            .str(why)
            .raw("}");
    }
    o.raw("],\"structures\":[");
    for (i, ((_, eps), s)) in structures.iter().zip(&sums).enumerate() {
        if i > 0 {
            o.raw(",");
        }
        structure_json(&mut o, s, eps);
    }
    o.raw("]");
    if let Some(t) = table {
        let (text, unmatched) = join(t, id, &sums)?;
        o.raw(",\"table\":").str(&text).raw(",\"unmatched\":[");
        for (i, u) in unmatched.iter().enumerate() {
            if i > 0 {
                o.raw(",");
            }
            o.str(u);
        }
        o.raw("]");
    }
    o.raw("}");
    Ok(o.0)
}
