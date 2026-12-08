//! The chemical readings of a text: `formula` (with an adduct of the catalogue of `adduct_table`, a charge sign or a signed shift in Da), `smiles` (syntax of the
//! line, not chemistry) and `inchi`. The formula itself is read by `formula_any::parse_formula_any`; nothing new is parsed here.

use super::{Bad, Ctx, Reading};
use crate::adduct_table::{ion_terms, names};
use crate::elements::{fmt, mass, split_offset, ELECTRON};
use crate::formula_any::parse_formula_any;
use crate::json::round;

const MZ_MIN: f64 = 1.0;

pub(super) fn readings(t: &str, ctx: &Ctx, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    formula(t, ctx, out, bad);
    smiles(t, out, bad);
    inchi(t, out, bad);
}

/// The adduct written after a formula: a whole name of the catalogue (`[M+Na]+`) or the part after the `M` of a one-molecule, one-charge name (`+Na`, `-H`).
fn split_adduct(head: &str) -> Option<(String, &'static str)> {
    let mut all: Vec<(&'static str, &'static str)> = Vec::new();
    for n in names() {
        all.push((n, n));
        if let (Some(inner), Some(z)) = (
            n.strip_prefix("[M")
                .and_then(|r| r.rfind(']').map(|j| &r[..j])),
            ion_terms(n),
        ) && z.0 == 1
            && z.2.abs() == 1
            && !inner.is_empty()
        {
            all.push((inner, n));
        }
    }
    crate::sortc::slice_by_key(&mut all, |(w, _)| std::cmp::Reverse(w.len()));
    all.into_iter().find_map(|(w, n)| {
        let rest = head.strip_suffix(w)?;
        (rest.ends_with(|c: char| c.is_ascii_alphanumeric() || c == ')'))
            .then(|| (rest.to_string(), n))
    })
}

/// The characters a formula text is made of; anything else is no formula.
fn formulaic(t: &str) -> bool {
    t.chars().any(char::is_alphabetic)
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || "()[]+-.,− ".contains(c))
}

/// The spellings of a text without capitals: each run of letters capitalised (`co` -> `Co`) and everything in capitals (`co` -> `CO`).
fn spellings(f: &str) -> (Vec<String>, bool) {
    if f.chars().any(|c| c.is_ascii_uppercase()) {
        return (vec![f.to_string()], false);
    }
    let (mut first, mut prev) = (String::new(), false);
    for c in f.chars() {
        first.push(if c.is_ascii_alphabetic() && !prev {
            c.to_ascii_uppercase()
        } else {
            c
        });
        prev = c.is_ascii_alphabetic();
    }
    let mut v = vec![first];
    let up = f.to_ascii_uppercase();
    if !v.contains(&up) {
        v.push(up);
    }
    (v, true)
}

fn find_span(t: &str, part: &str) -> (usize, usize) {
    let (h, p) = (t.to_ascii_lowercase(), part.to_ascii_lowercase());
    match h.find(&p).filter(|_| !p.is_empty()) {
        Some(i) => {
            let a = t[..i].chars().count();
            (a, a + part.chars().count())
        }
        None => (0, t.chars().count()),
    }
}

fn formula(t: &str, ctx: &Ctx, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    if !formulaic(t) {
        return;
    }
    let all = (0, t.chars().count());
    let (head, offset) = match split_offset(t) {
        Ok(x) => x,
        Err(_) => {
            let i = t.rfind(['+', '-']).unwrap_or(0);
            bad.push(Bad {
                prio: 3,
                key: "err.read.offset",
                span: (t[..i].chars().count(), all.1),
            });
            return;
        }
    };
    // the ion: an adduct of the catalogue, a charge sign, or nothing (the adduct of the polarity is then chosen and written)
    let (text, adduct, source, charge) = if let Some((r, n)) = split_adduct(&head) {
        (r, Some(n), "typed", 0)
    } else if let Some(r) = head
        .strip_suffix('+')
        .filter(|r| r.ends_with(|c: char| c.is_ascii_alphanumeric() || c == ')'))
    {
        (r.to_string(), None, "charge", 1)
    } else if let Some(r) = head
        .strip_suffix('-')
        .filter(|r| r.ends_with(|c: char| c.is_ascii_alphanumeric() || c == ')'))
    {
        (r.to_string(), None, "charge", -1)
    } else {
        let d = if ctx.pol < 0 { "[M-H]-" } else { "[M+H]+" };
        (head.clone(), Some(d), "default", 0)
    };
    let (spells, guessed) = spellings(&text);
    let mut first_err = None;
    let mut seen: Vec<String> = Vec::new();
    for s in spells {
        let f = match parse_formula_any(&s) {
            Ok(f) => f,
            Err(e) => {
                first_err.get_or_insert(e);
                continue;
            }
        };
        let hill = fmt(&f);
        if seen.contains(&hill) {
            continue;
        }
        seen.push(hill.clone());
        let m = mass(&f);
        let (ion, name, z) = match (adduct, charge) {
            (Some(a), _) => {
                let (k, sh, z) = ion_terms(a).expect("a name of the catalogue");
                (
                    (f64::from(k) * m + sh) / f64::from(z.abs()),
                    a,
                    i64::from(z.signum()),
                )
            }
            (None, c) => (m - f64::from(c) * ELECTRON, "", i64::from(c)),
        };
        let mz = ion + offset.unwrap_or(0.0);
        if mz < MZ_MIN {
            bad.push(Bad {
                prio: 1,
                key: "err.read.mzLow",
                span: all,
            });
            continue;
        }
        let typed = source != "default" || offset.is_some();
        let score = if guessed {
            40
        } else if text.chars().any(|c| c.is_ascii_digit() || c == '(') {
            70
        } else {
            55
        } + if typed && !guessed { 15 } else { 0 };
        let mut r = Reading::new("formula", score)
            .s("formula", &hill)
            .n("neutral_mass", round(m, 4))
            .s("adduct", name)
            .s("adduct_source", source)
            .i("pol", z)
            .n("mz", round(mz, 4));
        if let Some(d) = offset {
            r = r.n("offset_da", d);
        }
        if guessed {
            r = r.b("case_guessed", true);
        }
        out.push(r);
    }
    if let Some(e) = first_err.filter(|_| out.iter().all(|r| r.kind != "formula")) {
        let upper = t.starts_with(|c: char| c.is_ascii_uppercase() || c == '(');
        let key = match e.key {
            "err.formula.element" => "err.read.element",
            "err.formula.parens" => "err.read.parens",
            _ => "err.read.formula",
        };
        let part = e
            .params
            .iter()
            .find(|(k, _)| *k == "element")
            .map(|(_, v)| v.as_str());
        let span = part.filter(|_| !guessed).map_or(all, |p| find_span(t, p));
        bad.push(Bad {
            prio: if upper && t.chars().any(|c| c.is_ascii_digit()) {
                2
            } else {
                1
            },
            key,
            span,
        });
    }
}

/// `(atoms, structural)`, or the key and the span of the part that breaks the syntax.
type Syntax = Result<(i64, bool), (&'static str, (usize, usize))>;

fn smiles_syntax(c: &[char]) -> Syntax {
    let (mut i, mut atoms) = (0, 0i64);
    let (mut aromatic, mut structural, mut after_atom, mut bond, mut open) =
        (false, false, false, false, false);
    let mut parens: Vec<usize> = Vec::new();
    let mut rings: Vec<(String, usize, bool)> = Vec::new();
    while i < c.len() {
        let ch = c[i];
        let at = i;
        match ch {
            '[' => {
                let Some(j) = c[i..].iter().position(|x| *x == ']') else {
                    return Err(("err.read.smilesChar", (i, i + 1)));
                };
                if j < 2 || c[i + 1..i + j].contains(&'[') {
                    return Err(("err.read.smilesChar", (i, i + j + 1)));
                }
                i += j;
                (atoms, after_atom, bond, structural, open) = (atoms + 1, true, false, true, false);
            }
            'C' | 'B' if c.get(i + 1) == Some(if ch == 'C' { &'l' } else { &'r' }) => {
                i += 1;
                (atoms, after_atom, bond, open) = (atoms + 1, true, false, false);
            }
            'B' | 'C' | 'N' | 'O' | 'P' | 'S' | 'F' | 'I' => {
                (atoms, after_atom, bond, open) = (atoms + 1, true, false, false)
            }
            'c' | 'n' | 'o' | 'p' | 's' => {
                aromatic = true;
                (atoms, after_atom, bond, open) = (atoms + 1, true, false, false);
            }
            '(' if after_atom => {
                parens.push(i);
                (structural, open) = (true, true);
            }
            ')' if !parens.is_empty() && !open && !bond => {
                parens.pop();
                structural = true;
            }
            '0'..='9' | '%' if after_atom => {
                let id: String = if ch == '%' {
                    let d: String = c.iter().skip(i + 1).take(2).collect();
                    if d.len() != 2 || !d.chars().all(|x| x.is_ascii_digit()) {
                        return Err(("err.read.smilesChar", (i, c.len().min(i + 3))));
                    }
                    i += 2;
                    format!("%{d}")
                } else {
                    ch.to_string()
                };
                match rings.iter_mut().find(|(r, ..)| *r == id) {
                    Some(r) => r.2 = !r.2,
                    None => rings.push((id, at, true)),
                }
                (structural, bond) = (true, false);
            }
            '-' | '=' | '#' | '$' | ':' | '/' | '\\' if after_atom && !bond => {
                (bond, structural, open) = (true, ch != '-' || structural, false)
            }
            '.' if after_atom && !bond && !open => (after_atom, structural) = (false, true),
            _ => return Err(("err.read.smilesChar", (i, i + 1))),
        }
        i += 1;
    }
    if let Some(p) = parens.last() {
        return Err(("err.read.smilesBranch", (*p, *p + 1)));
    }
    if bond {
        return Err(("err.read.smilesEnd", (c.len(), c.len())));
    }
    if let Some((_, p, _)) = rings.iter().find(|r| r.2) {
        return Err(("err.read.smilesRing", (*p, *p + 1)));
    }
    if atoms == 0 || aromatic && rings.is_empty() {
        return Err(("err.read.smilesChar", (0, c.len())));
    }
    Ok((atoms, structural || !rings.is_empty()))
}

fn smiles(t: &str, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    if t.chars().any(char::is_whitespace) {
        return;
    }
    let c: Vec<char> = t.chars().collect();
    match smiles_syntax(&c) {
        Ok((atoms, structural)) => out.push(
            Reading::new("smiles", if structural { 85 } else { 60 })
                .s("smiles", t)
                .i("atoms", atoms),
        ),
        // only a text that looks like a structure (brackets, bonds, branches) is told what is wrong with it; a word is not
        Err((key, span))
            if t.contains(['(', ')', '=', '#', '[', ']', '%', '/', '\\', '.'])
                && !t.contains(['+']) =>
        {
            bad.push(Bad { prio: 3, key, span })
        }
        Err(_) => {}
    }
}

/// `InChI=1S/C2H6O/c1-2-3/h3H,2H2,1H3`: the prefix and a formula layer that reads; its formula is given when it is one component.
fn inchi(t: &str, out: &mut Vec<Reading>, bad: &mut Vec<Bad>) {
    let Some(rest) = t
        .get(..6)
        .filter(|p| p.eq_ignore_ascii_case("inchi="))
        .map(|_| &t[6..])
    else {
        return;
    };
    let std = rest.starts_with(['1']) && rest[1..].starts_with(['S', 's']);
    let ver = rest
        .find('/')
        .filter(|i| matches!(&rest[..*i], "1" | "1S" | "1s"));
    let layer = ver.map(|i| rest[i + 1..].split('/').next().unwrap_or(""));
    let from = |l: &str| t.find(l).map_or(0, |i| t[..i].chars().count());
    let Some(l) = layer.filter(|l| !l.is_empty()) else {
        bad.push(Bad {
            prio: 5,
            key: "err.read.inchi",
            span: (0, t.chars().count()),
        });
        return;
    };
    let comps: Vec<&str> = l.split('.').collect();
    let lead = l.chars().take_while(char::is_ascii_digit).count();
    let one = comps.len() == 1 && lead == 0;
    match parse_formula_any(l.trim_start_matches(|c: char| c.is_ascii_digit()).trim()) {
        Ok(f) => {
            let mut r = Reading::new("inchi", 98).s("inchi", t).b("standard", std);
            if one {
                r = r.s("formula", &fmt(&f));
            }
            out.push(r);
        }
        Err(_) if comps.len() > 1 => {
            out.push(Reading::new("inchi", 98).s("inchi", t).b("standard", std))
        }
        Err(_) => bad.push(Bad {
            prio: 5,
            key: "err.read.inchi",
            span: (from(l), from(l) + l.chars().count()),
        }),
    }
}
