//! `reflist/1` in review mode (`"review": true`): a target list to go through from the keyboard. Adds `id`, `rt_min`, `rt_unit` and `charge` to every item;
//! checks the unit of the retention time, the polarity, the adduct and the charge against each other BEFORE any m/z is derived; keeps the row id.
//! Nothing is guessed: a retention time with no unit, or a polarity that contradicts the adduct, is a wrong row with its own error.

use super::{column, error, item, polarity, separator, split, HEAD};
use crate::composition::adduct_atoms;
use crate::elements::{adducts, ion_mz, mass, parse_formula};
use crate::error::Result;
use crate::json::Value;
use crate::jsonb::{int, num, opt, text, write, Obj};

/// Longest run in minutes that is believed: a larger number is most likely seconds written as minutes.
const RT_MAX_MIN: f64 = 240.0;
/// Largest charge the list accepts.
const CHARGE_MAX: i64 = 6;

fn clean(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-' | '(' | ')' | '[' | ']'))
        .collect()
}

fn unit_of(word: &str) -> Option<&'static str> {
    match word {
        "min" | "mins" | "m" | "minute" | "minutes" => Some("min"),
        "s" | "sec" | "secs" | "second" | "seconds" => Some("s"),
        _ => None,
    }
}

/// The retention time column and the unit its header names (`rt_min`, `RT (s)`); `None` for the unit when the header does not say.
fn rt_column(head: &[String]) -> Option<(usize, Option<&'static str>)> {
    head.iter().enumerate().find_map(|(i, h)| {
        let c = clean(h);
        let rest = c
            .strip_prefix("retentiontime")
            .or_else(|| c.strip_prefix("rt"))?;
        if rest.is_empty() {
            Some((i, None))
        } else {
            unit_of(rest).map(|u| (i, Some(u)))
        }
    })
}

fn find(head: &[String], names: &[&str]) -> Option<usize> {
    head.iter().position(|h| names.contains(&clean(h).as_str()))
}

fn err_id(line: usize, id: &str, key: &str, field: &str, value: &str) -> Value {
    let e = error(line, key, field, value);
    let mut o = Obj::new();
    if let Value::Obj(kv) = &e {
        for (k, v) in kv {
            o.set(k, v.clone());
        }
    }
    o.set("id", text(id));
    o.done()
}

/// `{csv, name, review:true}` -> `reflist/1` with `review: true`.
pub(super) fn route(csv: &str, name: &str) -> Result<String> {
    let (mut items, mut errors): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    let mut seen = std::collections::BTreeSet::new();
    let mut rows = csv
        .trim_start_matches('\u{feff}')
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim_end_matches('\r')))
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    if let Some((hl, h)) = rows.next() {
        let sep = separator(h);
        let head = split(h, sep);
        let mut col: Vec<Option<usize>> = HEAD.iter().map(|(_, n)| column(&head, n)).collect();
        // `id` is the row id here, never the note
        let id_col = find(&head, &["id", "rowid", "targetid"]);
        if col[5].is_some() && col[5] == id_col {
            col[5] = find(
                &head,
                &["note", "comment", "source", "cas", "casrn", "description"],
            );
        }
        let rt = rt_column(&head);
        let unit_col = find(&head, &["rtunit", "rtunits", "unit"]);
        let charge_col = find(&head, &["charge", "z"]);
        let marks = Marks {
            decision: find(&head, &["decision", "review"]),
            file: find(&head, &["file", "datafile"]),
            scan: find(&head, &["scan", "scanid"]),
        };
        if col[0].is_none() && col[2].is_none() {
            errors.push(err_id(hl, "", "err.reflist.header", "header", h));
        } else {
            for (ln, l) in rows {
                let f = split(l, sep);
                let at = |c: Option<usize>| c.and_then(|i| f.get(i)).map_or("", String::as_str);
                let id = match at(id_col) {
                    "" => ln.to_string(),
                    s => s.to_string(),
                };
                match row(ln, &id, &col, &f, rt, (unit_col, charge_col), &marks) {
                    Ok(v) if seen.insert(id.clone()) => items.push(v),
                    Ok(_) => errors.push(err_id(ln, &id, "err.reflist.idTwice", "id", &id)),
                    Err(e) => errors.push(e),
                }
            }
        }
    } else {
        errors.push(err_id(1, "", "err.reflist.empty", "file", ""));
    }
    let compounds = items
        .iter()
        .filter_map(|v| v.get("name").and_then(Value::str))
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let o = Obj::new()
        .put("schema", text("reflist/1"))
        .put("name", text(name))
        .b("review", true)
        .i("compounds", compounds as i64)
        .put("items", Value::Arr(items))
        .put("errors", Value::Arr(errors))
        .done();
    Ok(write(&o))
}

type Extra = (Option<usize>, Option<usize>);

/// The columns of an earlier review that travel with the row: the analyst's decision (never a confidence level) and where it was made.
struct Marks {
    decision: Option<usize>,
    file: Option<usize>,
    scan: Option<usize>,
}

fn row(
    line: usize,
    id: &str,
    col: &[Option<usize>],
    f: &[String],
    rt: Option<(usize, Option<&'static str>)>,
    extra: Extra,
    marks: &Marks,
) -> std::result::Result<Value, Value> {
    let at = |c: Option<usize>| c.and_then(|i| f.get(i)).map_or("", String::as_str);
    let get = |k: usize| at(col[k]);
    let bad = |key: &str, field: &str, value: &str| err_id(line, id, key, field, value);
    let (pol_t, adduct) = (get(3), get(4));
    // the retention time: a number and a unit that the file states
    let rt_min = match rt {
        Some((i, header_unit)) if !at(Some(i)).is_empty() => {
            let t = at(Some(i));
            let v = match t.replace(',', ".").parse::<f64>() {
                Ok(v) if v.is_finite() && v >= 0.0 => v,
                _ => return Err(bad("err.reflist.rt", "rt", t)),
            };
            let cell = clean(at(extra.0));
            let unit = match (header_unit, cell.as_str()) {
                (Some(u), "") => u,
                (_, w) if !w.is_empty() => {
                    unit_of(w).ok_or_else(|| bad("err.reflist.rtUnit", "rt_unit", at(extra.0)))?
                }
                _ => return Err(bad("err.reflist.rtUnit", "rt_unit", "")),
            };
            let m = if unit == "s" { v / 60.0 } else { v };
            if m > RT_MAX_MIN {
                return Err(bad("err.reflist.rtRange", "rt", t));
            }
            Some(m)
        }
        _ => None,
    };
    let decision = at(marks.decision).to_lowercase();
    if !matches!(
        decision.as_str(),
        "" | "accepted" | "uncertain" | "rejected"
    ) {
        return Err(bad("err.reflist.decision", "decision", at(marks.decision)));
    }
    let scan = at(marks.scan);
    if !scan.is_empty() && scan.parse::<u64>().is_err() {
        return Err(bad("err.reflist.scan", "scan", scan));
    }
    // the charge, and what it must agree with
    let charge = match at(extra.1) {
        "" => None,
        t => match t.replace('+', "").parse::<i64>() {
            Ok(z) if z != 0 && z.abs() <= CHARGE_MAX => Some(z),
            _ => return Err(bad("err.reflist.charge", "charge", t)),
        },
    };
    let from_adduct = adduct_atoms(adduct).map(|(_, z)| i64::from(z));
    let tell = |p: i64| match p {
        1.. => "+",
        _ => "-",
    };
    if let (Some(z), Some(za)) = (charge, from_adduct)
        && z != za
    {
        return Err(bad(
            "err.reflist.chargeAdduct",
            "charge",
            &format!("{z} {adduct}"),
        ));
    }
    let said = polarity(pol_t).unwrap_or(0);
    let implied = from_adduct.or(charge.map(i64::signum)).unwrap_or(0);
    if said != 0 && implied != 0 && said.signum() != implied.signum() {
        let w = format!(
            "{} {}",
            tell(said),
            if adduct.is_empty() {
                tell(implied)
            } else {
                adduct
            }
        );
        return Err(bad("err.reflist.polarityAdduct", "polarity", &w));
    }
    // a charge over one with no m/z and no adduct: the proton adds or leaves `|z|` times
    let multi = charge.filter(|z| z.abs() > 1 && get(0).is_empty() && adduct.is_empty());
    // a name the export prefixed with an apostrophe (a spreadsheet would run `=...` as a formula) is read back as it was
    let name = match get(1).strip_prefix('\'') {
        Some(rest) if rest.starts_with(['=', '+', '@', '-']) => rest,
        _ => get(1),
    };
    let base = item(line, |k| match k {
        4 if multi.is_some() => "",
        1 => name,
        _ => get(k),
    });
    let v = match (base, multi) {
        (Ok(v), None) => v,
        (Err(e), _) => return Err(with_id(&e, id)),
        (Ok(v), Some(z)) => {
            let formula = get(2);
            let neutral = mass(
                &parse_formula(formula)
                    .map_err(|_| bad("err.reflist.formula", "formula", formula))?,
            );
            let h = ion_mz(neutral, "[M+H]+").unwrap_or(neutral) - neutral;
            let mz = (neutral + z as f64 * h) / z.abs() as f64;
            replace(
                &v,
                &[
                    ("mz", num((mz * 1e5).round() / 1e5)),
                    ("adduct", text("")),
                    ("pol", int(z.signum())),
                ],
            )
        }
    };
    let pol_ion = if said != 0 {
        said.signum()
    } else {
        v.get("pol").and_then(Value::f64).unwrap_or(0.0) as i64
    };
    let unknown = !adduct.is_empty() && !adducts().iter().any(|(a, _)| *a == adduct);
    debug_assert!(
        !unknown,
        "the base row refused an adduct that is not in the table"
    );
    let fields = [
        ("id", text(id)),
        ("rt_min", opt(rt_min)),
        ("decision", text(&decision)),
        ("file", text(at(marks.file))),
        ("scan", text(scan)),
        ("rt_unit", text(if rt_min.is_some() { "min" } else { "" })),
        (
            "charge",
            int(charge.unwrap_or(if multi.is_some() { 0 } else { pol_ion })),
        ),
    ];
    Ok(replace(&v, &fields))
}

fn with_id(e: &Value, id: &str) -> Value {
    replace(e, &[("id", text(id))])
}

/// The object `v` with the keys given set (added at the end when new).
fn replace(v: &Value, set: &[(&str, Value)]) -> Value {
    let mut o = Obj::new();
    if let Value::Obj(kv) = v {
        for (k, x) in kv {
            o.set(k, x.clone());
        }
    }
    for (k, x) in set {
        o.set(k, x.clone());
    }
    o.done()
}
