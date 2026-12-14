//! The delta of a partial structure (brackets in the Drawing): signed formulas, substituents in place of an H, named conjugates and swaps, read into
//! signed Hill formulas. One parser for parz/1, label/1 and the CLI, so site, app and CLI agree.

use mzlab_core::elements::{self, Formula};
use mzlab_core::error::{Error, Result};

/// A delta of a partial structure: signed formulas («+O -H2», spaces optional, «+O-H2» too) and substituents without a sign, each one in place of an H
/// at an unknown position («OH», «2 OH», «(OH)2», «Cl», «=O» in place of two H): a substituent is written back as its net change («OH» = «+O»).
/// Empty text = no delta. `error.grafo.delta` with the text when unreadable, `error.grafo.delta.radical` when a substituent leaves an odd electron count.
pub fn parse_delta(s: &str) -> Result<Vec<(i64, Formula)>> {
    let bad = || Error::new("error.grafo.delta").with("delta", s.trim());
    let mut out = vec![];
    let (mut sign, mut count) = (String::new(), None::<u64>);
    let glued = ["->", "\u{2192}", ">"].iter().fold(s.to_string(), |t, a| {
        t.replace(&format!(" {a} "), a)
            .replace(&format!(" {a}"), a)
            .replace(&format!("{a} "), a)
    });
    for tok in tokens(&glued) {
        let t = format!("{sign}{tok}");
        sign.clear();
        if matches!(t.as_str(), "+" | "-" | "\u{2212}") {
            sign = t;
        } else if count.is_some() && matches!(t.as_str(), "x" | "\u{d7}" | "*") {
            // «2 x OH»: the sign of the count, nothing to add
        } else if t.starts_with(['+', '-', '\u{2212}']) {
            if count.is_some() {
                return Err(bad());
            }
            signed(&t, &mut out).ok_or_else(bad)?;
        } else if t.bytes().all(|b| b.is_ascii_digit()) {
            count = Some(
                t.parse()
                    .ok()
                    .filter(|&n| n > 0 && n <= MAX_COUNT && count.is_none())
                    .ok_or_else(bad)?,
            );
        } else if let Some((a, b)) = t
            .split_once("->")
            .or_else(|| t.split_once('\u{2192}'))
            .or_else(|| t.split_once('>'))
        {
            // «Cl→H»: one group swapped for another (a dehalogenation), `count` times
            let k = count.take().unwrap_or(1);
            let (a, b) = (
                elements::parse_formula(a).map_err(|_| bad())?,
                elements::parse_formula(b).map_err(|_| bad())?,
            );
            if (odd_atoms(&a) + odd_atoms(&b)) % 2 == 1 {
                return Err(Error::new("error.grafo.delta.radical").with("delta", s.trim()));
            }
            for (sign, f) in [(-1, a), (1, b)] {
                out.push((sign, scaled(f, k).ok_or_else(bad)?));
            }
        } else {
            substituent(&t, count.take().unwrap_or(1), &mut out).map_err(|e| {
                if e {
                    Error::new("error.grafo.delta.radical").with("delta", s.trim())
                } else {
                    bad()
                }
            })?;
        }
    }
    if count.is_some() || !sign.is_empty() {
        return Err(bad());
    }
    Ok(out)
}

/// The words of a delta. A plain formula or number right after a signed term, in the same comma part, belongs to it («+C2 H4» = «+C2H4», «-H 2» =
/// «-H2», as before substituents were read); a comma ends a term («+O, OH»).
fn tokens(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for part in s.split(',') {
        let mut after_signed = false;
        for w in part.split_whitespace() {
            let plain = w.bytes().all(|b| b.is_ascii_digit())
                || (!w.starts_with(['=', '(', '+', '-', '\u{2212}'])
                    && !w.contains(['>', '\u{2192}'])
                    && conjugate(w).is_none()
                    && elements::parse_formula(w).is_ok());
            match out.last_mut() {
                // «+ O»: a sign alone takes the next word; a plain word after a signed term joins it
                Some(last)
                    if matches!(last.as_str(), "+" | "-" | "\u{2212}")
                        || (after_signed && plain) =>
                {
                    last.push_str(w)
                }
                _ => out.push(w.to_string()),
            }
            after_signed = out
                .last()
                .is_some_and(|t| t.starts_with(['+', '-', '\u{2212}']));
        }
    }
    out.retain(|t| !t.is_empty());
    out
}

/// «+O-H2»: signed terms one after the other.
fn signed(t: &str, out: &mut Vec<(i64, Formula)>) -> Option<()> {
    let mut rest = t;
    while !rest.is_empty() {
        let sign = match rest.chars().next() {
            Some('+') => 1,
            Some('-') | Some('\u{2212}') => -1,
            _ => return None,
        };
        rest = &rest[rest.chars().next().map_or(1, char::len_utf8)..];
        let end = rest.find(['+', '-', '\u{2212}']).unwrap_or(rest.len());
        let d = rest[..end].bytes().take_while(u8::is_ascii_digit).count();
        let k: u64 = if d > 0 {
            rest[..d].parse().ok().filter(|&k| k > 0)?
        } else {
            1
        }; // «-2H» = «-H2»
        if let Some(net) = conjugate(&rest[d..end]) {
            // «-GlcA»: a conjugate taken away (or added) by name, as its net change
            for (s, f) in parse_delta(net).ok()? {
                out.push((s * sign, scaled(f, k)?));
            }
        } else {
            out.push((
                sign,
                scaled(elements::parse_formula(&rest[d..end]).ok()?, k)?,
            ));
        }
        rest = &rest[end..];
    }
    Some(())
}

/// Largest count of one element a delta term may carry: far above any real change, far below an overflow.
const MAX_COUNT: u64 = 10_000;

/// `f` times `k`; None past `MAX_COUNT`.
fn scaled(f: Formula, k: u64) -> Option<Formula> {
    f.into_iter()
        .map(|(e, c)| c.checked_mul(k).filter(|&v| v <= MAX_COUNT).map(|v| (e, v)))
        .collect()
}

/// Atoms of odd valence (H, D, halogens, N, P, Na, K): an odd total in a change leaves an unpaired electron.
fn odd_atoms(f: &Formula) -> u64 {
    f.iter()
        .filter(|(e, _)| {
            matches!(
                e.as_str(),
                "H" | "D" | "F" | "Cl" | "Br" | "I" | "N" | "P" | "Na" | "K"
            )
        })
        .map(|(_, c)| c)
        .sum()
}

/// Named groups of metabolism and transformation products, by abbreviation or name (any case), as their net change.
pub const CONJUGATES: [(&str, &str, &str); 11] = [
    ("Me", "methyl", "+CH2"),
    ("Et", "ethyl", "+C2H4"),
    ("Ac", "acetyl", "+C2H2O"),
    ("GlcA", "glucuronide", "+C6H8O6"),
    ("Hex", "glucoside", "+C6H10O5"),
    ("Sulf", "sulfate", "+SO3"),
    ("GSH", "glutathione", "+C10H15N3O6S"),
    ("Cys", "cysteine", "+C3H5NO2S"),
    ("NAC", "mercapturate", "+C5H7NO3S"),
    ("Gly", "glycine", "+C2H3NO"),
    ("Tau", "taurine", "+C2H5NO2S"),
];

fn conjugate(g: &str) -> Option<&'static str> {
    CONJUGATES
        .iter()
        .find(|c| c.0.eq_ignore_ascii_case(g) || c.1.eq_ignore_ascii_case(g))
        .map(|c| c.2)
}

/// «2OH», «2xOH», «(OH)2», «=O» (`n` from a count written before, as in «2 OH»): `n` groups, each in place of one H (two with «=»), as the net gain and
/// loss. Err(true) when the result would have an odd electron count (a group of odd valence parity, like «O» for one H), Err(false) when unreadable.
fn substituent(t: &str, n: u64, out: &mut Vec<(i64, Formula)>) -> std::result::Result<(), bool> {
    let d = t.bytes().take_while(u8::is_ascii_digit).count();
    let mut n = if d > 0 {
        t[..d]
            .parse::<u64>()
            .ok()
            .and_then(|k| k.checked_mul(n))
            .ok_or(false)?
    } else {
        n
    };
    let mut g = t[d..].trim_start_matches(['x', '\u{d7}', '*']);
    if d == 0 && g.len() != t.len() || n == 0 {
        return Err(false);
    }
    if let Some(net) = conjugate(g) {
        // a named group is its net change already (a conjugate takes the place of an H of the molecule and of its own)
        for (sign, f) in parse_delta(net).map_err(|_| false)? {
            out.push((sign, scaled(f, n).ok_or(false)?));
        }
        return Ok(());
    }
    let h = if let Some(r) = g.strip_prefix('=') {
        g = r;
        2
    } else {
        1
    };
    if let Some(r) = g
        .strip_prefix('(')
        .and_then(|r| r.rsplit_once(')'))
        .filter(|(i, k)| !i.contains(['(', ')']) && k.bytes().all(|b| b.is_ascii_digit()))
    {
        let k = if r.1.is_empty() {
            1
        } else {
            r.1.parse::<u64>().map_err(|_| false)?
        };
        n = n.checked_mul(k).filter(|&v| v > 0).ok_or(false)?; // «(OH)0» is no group
        g = r.0;
    }
    if n > MAX_COUNT {
        return Err(false);
    }
    let f = elements::parse_formula(g).map_err(|_| false)?;
    // atoms of odd valence plus the H replaced: odd = an unpaired electron
    if (odd_atoms(&f) + h) % 2 == 1 {
        return Err(true);
    }
    let f = scaled(f, n).ok_or(false)?;
    let mut net: Vec<(String, i64)> = f.iter().map(|(e, c)| (e.clone(), *c as i64)).collect();
    match net.iter_mut().find(|(e, _)| e == "H") {
        Some(x) => x.1 -= (h * n) as i64,
        None => net.push(("H".into(), -((h * n) as i64))),
    }
    let part = |gain: bool| -> Formula {
        net.iter()
            .filter(|(_, c)| (*c > 0) == gain && *c != 0)
            .map(|(e, c)| (e.clone(), c.unsigned_abs()))
            .collect()
    };
    for (s, f) in [(1, part(true)), (-1, part(false))] {
        if !f.is_empty() {
            out.push((s, f));
        }
    }
    Ok(())
}
