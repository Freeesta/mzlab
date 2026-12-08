//! The numeric readings of a text: `number`, `mz` (bare, with a tolerance `412.25 5 ppm` / `412.25 ±0.01`, or with a signed shift `288.2+16`), `rt` (`4.2 min`, `rt 4.2`)
//! and `range` (`250.8-251.5`, `rt 4-5`: the second number larger, the rule of `elements::split_offset`).

use super::{Bad, Ctx, Reading};
use crate::elements::split_offset;

/// The lowest m/z of an ion (H+ is 1.007): below it a text is not an m/z.
const MZ_MIN: f64 = 1.0;

/// A plain decimal number: optional sign, digits, one point or comma and digits; no exponent, no letters.
pub(super) fn parse_num(s: &str) -> Option<f64> {
    let b = s.trim();
    let d = b.strip_prefix(['+', '-']).unwrap_or(b);
    let mut sep = 0;
    let mut digits = 0;
    for c in d.chars() {
        match c {
            '0'..='9' => digits += 1,
            '.' | ',' => sep += 1,
            _ => return None,
        }
    }
    if digits == 0 || sep > 1 {
        return None;
    }
    b.replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// The same character count, the signs of a minus written in other ways as `-`.
pub(super) fn norm(t: &str) -> String {
    t.chars()
        .map(|c| {
            if matches!(c, '−' | '–' | '—') {
                '-'
            } else {
                c
            }
        })
        .collect()
}

fn decimals(s: &str) -> usize {
    s.trim().rsplit_once(['.', ',']).map_or(0, |(_, f)| f.len())
}

/// The text without a trailing alphabetic word and that word in lower case (`4.2 min` -> `4.2`, `min`).
fn tail_word(s: &str) -> (&str, String) {
    let w = s.trim_end().len()
        - s.trim_end()
            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
            .len();
    let t = s.trim_end();
    (
        t[..t.len() - w].trim_end(),
        t[t.len() - w..].to_ascii_lowercase(),
    )
}

/// `rt` of the text before the number: `rt 4.2`, `RT: 4.2`, `rt=4.2`.
fn rt_label(s: &str) -> Option<&str> {
    let l = s.len().min(2);
    if !s.is_char_boundary(l) || !s[..l].eq_ignore_ascii_case("rt") {
        return None;
    }
    let r = s[l..].trim_start_matches([' ', ':', '=']);
    r.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',')
        .then_some(r)
}

/// The two numbers of `A-B` or `A to B`, the second one unsigned.
fn two(s: &str) -> Option<(f64, f64)> {
    let s = s.replace(" to ", "-").replace("..", "-");
    let c: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    c.match_indices('-')
        .filter(|(i, _)| *i > 0)
        .find_map(|(i, _)| {
            let (l, r) = (&c[..i], &c[i + 1..]);
            let ok = r.starts_with(|ch: char| ch.is_ascii_digit() || ch == '.' || ch == ',');
            match (parse_num(l), parse_num(r)) {
                (Some(a), Some(b)) if ok => Some((a, b)),
                _ => None,
            }
        })
}

fn tol_unit(w: &str) -> bool {
    matches!(w, "ppm" | "da" | "mda")
}

pub(super) fn readings(t: &str, ctx: &Ctx, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    let n = norm(t);
    let (labelled, body) = match rt_label(&n) {
        Some(r) => (true, r),
        None => (false, n.as_str()),
    };
    let (core, word) = tail_word(body);
    let rt_unit = matches!(word.as_str(), "min" | "s" | "sec");
    let tol = tol_unit(&word);
    let rt_like = labelled || rt_unit;
    // `rt`: one number, in minutes
    if rt_like && let Some(v) = parse_num(if rt_unit { core } else { body }).filter(|v| *v >= 0.0) {
        let min = if word == "min" || !rt_unit {
            v
        } else {
            v / 60.0
        };
        let sc = if labelled && rt_unit { 95 } else { 92 };
        out.push(
            Reading::new("rt", sc)
                .n("value", crate::json::round(min, 6))
                .s("unit", "min"),
        );
    }
    // `range`: A-B with B larger
    if (!tol || rt_like)
        && let Some((lo, hi)) = two(if rt_unit { core } else { body })
        && hi > lo
        && (rt_like && lo >= 0.0 || !rt_like && lo >= MZ_MIN)
    {
        let sc = if rt_like { 95 } else { 93 };
        out.push(
            Reading::new("range", sc)
                .n("lo", lo)
                .n("hi", hi)
                .s("axis", if rt_like { "rt" } else { "mz" }),
        );
    }
    if rt_like {
        return;
    }
    // `mz` with a tolerance: `412.25 5 ppm`, `412.25 ±0.01`, `412.25 ± 5 ppm`
    let (body2, unit) = if tol {
        (core, word.as_str())
    } else {
        (body, "")
    };
    let signed = body2.replace("+/-", "±").replace("+-", "±");
    if let Some((l, r)) = signed.split_once('±') {
        if let (Some(v), Some(d)) = (parse_num(l), parse_num(r)).filter_pair() {
            tolerance(out, v, d, if unit.is_empty() { "da" } else { unit });
        }
        return;
    }
    let tk: Vec<&str> = body2.split_whitespace().collect();
    if tol
        && tk.len() == 2
        && let (Some(v), Some(d)) = (parse_num(tk[0]), parse_num(tk[1])).filter_pair()
    {
        tolerance(out, v, d, unit);
        return;
    }
    if let Some(v) = parse_num(&n) {
        out.push(Reading::new("number", 80).n("value", v));
        if v >= MZ_MIN {
            let fits = if ctx.hr {
                decimals(&n) >= 2
            } else {
                decimals(&n) <= 1
            };
            let sc = if v < 50.0 {
                55
            } else if fits {
                88
            } else {
                62
            };
            out.push(Reading::new("mz", sc).n("value", v));
        }
        return;
    }
    offset(t, &n, out, bad);
}

trait Pair {
    fn filter_pair(self) -> (Option<f64>, Option<f64>);
}
impl Pair for (Option<f64>, Option<f64>) {
    /// Both or neither, and a positive m/z with a positive tolerance.
    fn filter_pair(self) -> (Option<f64>, Option<f64>) {
        match self {
            (Some(v), Some(d)) if v >= MZ_MIN && d > 0.0 => (Some(v), Some(d)),
            _ => (None, None),
        }
    }
}

fn tolerance(out: &mut Vec<Reading>, v: f64, d: f64, unit: &str) {
    out.push(
        Reading::new("mz", 95)
            .n("value", v)
            .n("tol", d)
            .s("tol_unit", unit),
    );
}

/// `288.2+16`: a bare m/z and a signed shift (`elements::split_offset`).
fn offset(t: &str, n: &str, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    let numeric = |h: &str| {
        !h.is_empty()
            && h.chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    };
    let span = |from: usize| (t[..from].chars().count(), t.chars().count());
    match split_offset(n) {
        Ok((head, Some(d))) if numeric(&head) => {
            let Some(v) = parse_num(&head) else { return };
            if v + d < MZ_MIN {
                bad.push(Bad {
                    prio: 1,
                    key: "err.read.mzLow",
                    span: (0, t.chars().count()),
                });
            } else {
                out.push(
                    Reading::new("mz", if v >= 50.0 { 90 } else { 50 })
                        .n("value", v)
                        .n("offset_da", d)
                        .n("mz", crate::json::round(v + d, 6)),
                );
            }
        }
        Err(_) => {
            let flat: String = n.chars().filter(|c| !c.is_whitespace()).collect();
            if flat.rfind(['+', '-']).is_some_and(|i| {
                i > 0
                    && flat[..i]
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
            }) {
                bad.push(Bad {
                    prio: 3,
                    key: "err.read.offset",
                    span: span(t.rfind(['+', '-', '−', '–', '—']).unwrap_or(0)),
                });
            }
        }
        _ => {}
    }
}
