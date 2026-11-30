//! `tp.suspects`: the hypotheses of `tp.generate` (`hypotheses/3`) written as a `.mzfeat` feature table, one row per hypothesis (m/z, RT window, adduct,
//! source rule), so `features.union` can take the suspects beside a measured table. The table has no sample cells (`files` = 0). The RT window of a row is
//! its own `rt_ref` when the hypothesis has one, else the parent RT `rt` +- `rt_win`, else the whole run `0..rt_end`; the recipe text of the table logs the
//! window source of every row. Bytes in, bytes out: `flow run` and the browser module call `suspects_table`, so the files are the same.

use crate::rowident::adduct_names;
use crate::sortc::SortC;
use crate::store::{write_table_like, Origin};
use crate::table::{Aligned, RowQ};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, Out, Value};

/// A hypothesis as one row of the table.
struct Row {
    mz: f64,
    mass: f64,
    ion: u8,
    src: u8,
    id: i64,
    label: String,
    window: (f64, f64),
    how: &'static str,
}

fn number(params: &[(String, Value)], name: &str, default: f64) -> Result<f64> {
    match params.iter().find(|(k, _)| k == name) {
        None => Ok(default),
        Some((_, v)) => v
            .f64()
            .filter(|x| x.is_finite() && *x >= 0.0)
            .ok_or_else(|| Error::new("err.suspects.param").with("name", name)),
    }
}

/// The source bits of a hypothesis from the names the registry writes (`hypo::SRC_*`).
fn source_bits(names: &[Value]) -> u8 {
    names.iter().filter_map(Value::str).fold(0, |b, n| {
        b | match n {
            "rule" => crate::hypo::SRC_RULE,
            "suspects" => crate::hypo::SRC_SUSPECT,
            "family" => crate::hypo::SRC_FAMILY,
            "imported" => crate::hypo::SRC_IMPORTED,
            "cleavage" => crate::hypo::SRC_CLEAVAGE,
            "network" => crate::hypo::SRC_NETWORK,
            _ => 0,
        }
    })
}

/// The `.mzfeat` of the hypotheses `registry` (the text of `hypotheses/3`) under the parameters `rt`, `rt_win` and `rt_end` (minutes; `rt` 0 = unknown).
pub fn suspects_table(params: &[(String, Value)], registry: &[u8]) -> Result<Vec<u8>> {
    let (rt, win, end) = (
        number(params, "rt", 0.0)?,
        number(params, "rt_win", 1.0)?,
        number(params, "rt_end", 60.0)?,
    );
    let v = parse(registry).map_err(|_| Error::new("err.suspects.registry"))?;
    crate::hypo::check_registry_format(&v).map_err(|_| Error::new("err.suspects.registry"))?;
    let adducts = adduct_names();
    let mut rows: Vec<Row> = v
        .get("hypotheses")
        .map(Value::arr)
        .unwrap_or(&[])
        .iter()
        .filter_map(|h| {
            let mz = h.get("mz").and_then(Value::f64).filter(|m| *m > 0.0)?;
            let own = h.get("rt_ref").and_then(Value::f64).filter(|r| *r > 0.0);
            let (window, how) = match own {
                Some(r) => ((r - win, r + win), "rt_ref"),
                None if rt > 0.0 => ((rt - win, rt + win), "parent"),
                None => ((0.0, end), "run"),
            };
            let adduct = h.get("adduct").and_then(Value::str).unwrap_or("");
            Some(Row {
                mz,
                mass: h.get("mass").and_then(Value::f64).unwrap_or(0.0),
                ion: adducts
                    .iter()
                    .position(|a| *a == adduct)
                    .map_or(0, |i| i as u8 + 1),
                src: source_bits(h.get("sources").map(Value::arr).unwrap_or(&[])) << 1,
                id: h.get("id").and_then(Value::f64).map_or(0, |i| i as i64),
                label: h
                    .get("label")
                    .and_then(Value::str)
                    .unwrap_or("")
                    .to_string(),
                window: (window.0.max(0.0), window.1),
                how,
            })
        })
        .collect();
    if rows.is_empty() {
        return Err(Error::new("err.suspects.empty"));
    }
    // the order that defines the row ids: m/z, then RT, then the hypothesis id (the registry order)
    let mid = |r: &Row| (r.window.0 + r.window.1) / 2.0;
    rows.sortc_by(|a, b| {
        a.mz.total_cmp(&b.mz)
            .then(mid(a).total_cmp(&mid(b)))
            .then(a.id.cmp(&b.id))
    });
    let mut t = Aligned::with_capacity(0, rows.len());
    for r in &rows {
        t.mz.push(r.mz);
        t.rt.push(mid(r));
        t.meta.push(&RowQ {
            rt_lo: r.window.0 as f32,
            rt_hi: r.window.1 as f32,
            ..RowQ::NONE
        });
        t.ident.neutral.push(r.mass);
        t.ident.ion.push(r.ion);
        t.ident.src.push(r.src);
    }
    let polarity = v
        .get("polarity")
        .and_then(Value::f64)
        .map_or(1, |p| p as i64);
    Ok(write_table_like(
        &t,
        &recipe(&rows, (rt, win, end), polarity),
        &Origin::default(),
    ))
}

/// The recipe text of the table: the parameters, the polarity of the registry and, for every row, its hypothesis, label and the source of its RT window.
fn recipe(rows: &[Row], (rt, win, end): (f64, f64, f64), polarity: i64) -> String {
    let mut o = Out::default();
    o.raw("{\"step\":\"tp.suspects@1\",\"polarity\":")
        .int(polarity);
    o.raw(",\"rt\":")
        .num(rt)
        .raw(",\"rt_win\":")
        .num(win)
        .raw(",\"rt_end\":")
        .num(end);
    o.raw(",\"rows\":[");
    for (i, r) in rows.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" });
        o.raw("{\"id\":")
            .int(i as i64 + 1)
            .raw(",\"hypothesis\":")
            .int(r.id);
        o.raw(",\"label\":")
            .str(&r.label)
            .raw(",\"window\":")
            .str(r.how)
            .raw("}");
    }
    o.raw("]}");
    o.0
}
