//! The `link` slot of `feature-slots/1`: the three pillars of the link of a product row to its parent, read from the `pillars/1` of `tp.pillars` given
//! beside the table. Each pillar is copied as the step wrote it (sign, reason, numbers); nothing is combined or judged here. A `pillars/1` of another
//! table (another row count, a row id it lacks, another m/z) is `err.pillars.table`, never ignored.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, write_value, Out, Value};

use crate::aligned::Aligned;

fn bad(field: &str, detail: String) -> Error {
    Error::new("err.pillars.table")
        .with("field", field)
        .with("detail", detail)
}

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::f64).filter(|x| x.is_finite())
}

/// The `pillars/1` text, checked against the table: its row count is the table's and every row names a row the table has, at its m/z.
/// An empty text is `None`: no pillars were given.
pub fn read(text: &str, t: &Aligned) -> Result<Option<Value>> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let v = parse(text.as_bytes()).map_err(|_| bad("text", "not JSON".into()))?;
    let schema = v.get("schema").and_then(Value::str).unwrap_or("");
    if schema != "pillars/1" {
        return Err(bad("schema", schema.to_string()));
    }
    let n = v.get("table").and_then(|x| num(x, "rows"));
    if n != Some(t.len() as f64) {
        return Err(bad("rows", n.unwrap_or(f64::NAN).to_string()));
    }
    for row in v.get("rows").map_or(&[][..], Value::arr) {
        let id =
            num(row, "id").filter(|i| *i >= 1.0 && i.fract() == 0.0 && *i <= f64::from(u32::MAX));
        let Some(r) = id.and_then(|i| t.row_of_id(i as u32)) else {
            return Err(bad("row", num(row, "id").unwrap_or(f64::NAN).to_string()));
        };
        if !num(row, "mz").is_some_and(|mz| (mz - t.mz[r]).abs() <= 1e-4) {
            return Err(bad("mz", num(row, "mz").unwrap_or(f64::NAN).to_string()));
        }
    }
    Ok(Some(v))
}

/// The evidence of the slot for row `id`: the parent (id, m/z, RT), the change, `n_supports` and the three pillars as `tp.pillars` wrote them.
/// `None` when the pillars hold no line for the row (`tp.link` did not interpret it: the parent itself, or a row it left out).
pub fn evidence(v: &Value, id: u32) -> Option<String> {
    let row = v
        .get("rows")?
        .arr()
        .iter()
        .find(|r| num(r, "id") == Some(f64::from(id)))?;
    let mut o = Out::default();
    o.raw("{\"parent\":");
    match v.get("parent") {
        Some(p) => {
            o.raw("{\"id\":")
                .opt(num(p, "id"))
                .raw(",\"mz\":")
                .opt(num(p, "mz"))
                .raw(",\"rt_min\":")
                .opt(num(p, "rt_min"))
                .raw("}");
        }
        None => {
            o.raw("null");
        }
    }
    for k in ["delta", "n_supports", "ms2", "rt", "kinetics"] {
        o.raw(",").str(k).raw(":");
        write_value(&mut o, row.get(k).unwrap_or(&Value::Null));
    }
    o.raw("}");
    Some(o.0)
}
