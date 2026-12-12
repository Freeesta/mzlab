//! Names of the contaminant lists in the search box: one entry per name and formula (the preferred adduct kept), found by every word of the
//! text with accents and punctuation ignored; each offers its XIC and its features in the table at the m/z of its ion.

use super::{f, quote, s, table_rows, Answer, Ask, Req, Row};
use crate::error::Result;
use crate::json::{parse, Value};
use crate::sortc;

/// Most names of the lists offered for a word.
const MAX_NAMES: usize = 3;

/// A name of the lists: lower case, accents and punctuation off.
struct Name {
    name: String,
    formula: String,
    adduct: String,
    key: String,
}

/// `C2H4Ox3` (a repeat count written as a suffix) -> `C6H12O3`.
pub(super) fn plain_formula(fm: &str) -> String {
    let Some((head, n)) = fm
        .rsplit_once('x')
        .filter(|(h, n)| !h.is_empty() && !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
    else {
        return fm.to_string();
    };
    let k: u64 = n.parse().unwrap_or(1);
    let mut out = String::new();
    let b = head.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_uppercase() {
            let mut j = i + 1;
            if j < b.len() && b[j].is_ascii_lowercase() {
                j += 1;
            }
            let d = b[j..].iter().take_while(|c| c.is_ascii_digit()).count();
            let c: u64 = if d > 0 {
                head[j..j + d].parse().unwrap_or(1)
            } else {
                1
            };
            out.push_str(&head[i..j]);
            if c * k != 1 {
                out.push_str(&(c * k).to_string());
            }
            i = j + d;
        } else {
            out.push(char::from(b[i]));
            i += 1;
        }
    }
    out
}

/// One entry per name and formula of the lists, the preferred adduct kept ([M+H]+, [M-H]-, [M]+, [M]- first).
fn name_rows(list: &[Value]) -> Vec<Name> {
    let rank = |a: &str| {
        ["[M+H]+", "[M-H]-", "[M]+", "[M]-"]
            .iter()
            .position(|x| *x == a)
            .unwrap_or(9)
    };
    let mut out: Vec<Name> = Vec::new();
    for x in list {
        let (name, fm) = (s(x, "name"), s(x, "formula"));
        if name.is_empty() || fm.is_empty() {
            continue;
        }
        let (fm, ad) = (plain_formula(fm), s(x, "adduct"));
        match out.iter_mut().find(|r| r.name == name && r.formula == fm) {
            Some(r) if rank(ad) < rank(&r.adduct) => r.adduct = ad.to_string(),
            Some(_) => {}
            None => out.push(Name {
                name: name.to_string(),
                formula: fm,
                adduct: ad.to_string(),
                key: crate::molecules::fold(name),
            }),
        }
    }
    out
}

/// A word of three letters or more: the names of the lists that hold every word of it (names that start with it first), their XIC and
/// their features in the table at the m/z of their ion.
#[inline(never)]
pub(super) fn for_word(q: &Req, out: &mut Answer) -> Result<()> {
    if q.text.trim().chars().count() < 3 || (!q.scans && q.table.is_none_or(<[Value]>::is_empty)) {
        return Ok(());
    }
    let Some(list) = q.names else {
        out.needs.push("names");
        return Ok(());
    };
    let w = crate::molecules::fold(&q.text);
    let words: Vec<&str> = w.split_whitespace().collect();
    if words.is_empty() {
        return Ok(());
    }
    let q1 = words.join(" ");
    let rows: Vec<Name> = name_rows(list)
        .into_iter()
        .filter(|r| words.iter().all(|t| r.key.contains(t)))
        .collect();
    let rank = |r: &Name| {
        if r.key.starts_with(&q1) {
            0
        } else if r.key.contains(&format!(" {q1}")) {
            1
        } else {
            2
        }
    };
    let mut order: Vec<(u8, usize, usize)> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| (rank(r), r.key.len(), i))
        .collect();
    sortc::by(&mut order, |a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let names: Vec<&Name> = order.iter().take(MAX_NAMES).map(|o| &rows[o.2]).collect();
    let ad = |r: &Name| {
        if r.adduct.is_empty() {
            "[M+H]+".to_string()
        } else {
            r.adduct.clone()
        }
    };
    if q.scans {
        let rows: Vec<String> = names
            .iter()
            .map(|r| {
                let args = format!(
                    "{{\"formula\":{},\"adducts\":[{}]}}",
                    quote(&r.formula),
                    quote(&ad(r))
                );
                Row::new("xic", "")
                    .v("name", &r.name)
                    .v("formula", &r.formula)
                    .act("", "xic", &args)
            })
            .collect();
        if !rows.is_empty() {
            out.groups.push(("xicname", "pal.res.xic", rows));
        }
    }
    for r in names.iter().copied() {
        let ion = crate::elements::formula_mz(&r.formula, Some(&ad(r))).ok();
        let mz = ion
            .and_then(|t| parse(t.as_bytes()).ok())
            .and_then(|j| f(&j, "mz"));
        if let Some(m) = mz {
            out.groups
                .extend(table_rows(q, out.hr, &Ask::Mz(vec![m]), &r.name));
        }
    }
    Ok(())
}
