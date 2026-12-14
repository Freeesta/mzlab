//! Cuts of a drawn structure (the page sends a V2000 molfile, see `Mol::from_molfile`): the two pieces of a bond with formula, neutral mass and m/z of [F+H]+.

use mzlab_core::elements::{self, Formula};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::Out;

use super::graph::{add_h, hydrolysable, Mol};
use crate::sortc::SortC;

/// Atoms reached from `start` without crossing bond `skip`.
fn reach(m: &Mol, start: usize, skip: usize) -> Vec<bool> {
    let mut seen = vec![false; m.atoms.len()];
    seen[start] = true;
    let mut st = vec![start];
    while let Some(u) = st.pop() {
        for (v, kk) in &m.adj[u] {
            if *kk != skip && !seen[*v] {
                seen[*v] = true;
                st.push(*v);
            }
        }
    }
    seen
}

/// Hill formula with isotope labels in front of their element («13CH4»), and the charge as a suffix («H4N+», «C2H6N2+2»).
fn fmt_ion(f: &Formula, z: i32) -> String {
    let base = |e: &str| {
        e.trim_start_matches(|c: char| c.is_ascii_digit())
            .to_string()
    };
    let key = |e: &String| (!matches!(e.as_str(), "C" | "H"), e == "H", e.clone());
    let mut els: Vec<String> = f.iter().map(|(e, _)| base(e)).collect();
    els.sortc_by(|a, b| key(a).cmp(&key(b)));
    els.dedup();
    let mut out = String::new();
    for e in &els {
        let mut parts: Vec<&(String, u64)> = f.iter().filter(|(k, _)| base(k) == *e).collect();
        parts.sortc_by(|a, b| (a.0.len() == e.len()).cmp(&(b.0.len() == e.len())));
        for (k, n) in parts {
            out += k;
            if *n > 1 {
                out += &n.to_string();
            }
        }
    }
    match z {
        0 => out,
        1 => out + "+",
        -1 => out + "-",
        _ => format!("{out}{}{}", if z > 0 { "+" } else { "-" }, z.abs()),
    }
}

/// m/z of a species of formal charge `z`: the ion itself (mass minus or plus the electrons, per charge); neutral is [F+H]+.
fn mz_of(mass: f64, z: i32) -> f64 {
    if z == 0 {
        return elements::ion_mz(mass, "[M+H]+").unwrap_or(mass);
    }
    (mass - z as f64 * elements::ELECTRON) / z.abs() as f64
}

/// `{"atoms":[..],"formula","mass","mz"}` of one side of a cut: the side closes with `h` hydrogens (the bond order, as in `cleavages`). A neutral side gives
/// `mz` of [F+H]+; a side with a formal charge is the ion itself (no extra H+) and says its `charge`. A side with an odd electron count (a radical mark
/// drawn on it) says `odd`: the neutral is a radical and its ion an odd-electron one (M+•), as `label/1` counts it.
fn side_json(o: &mut Out, m: &Mol, keep: &[bool], h: u64) {
    let f = add_h(m.formula_of(keep), h, 0);
    let z: i32 = m
        .atoms
        .iter()
        .zip(keep)
        .filter(|(_, k)| **k)
        .map(|(a, _)| a.charge)
        .sum();
    let mass = elements::mass(&f);
    o.raw("{\"atoms\":[");
    for (n, i) in (0..keep.len()).filter(|i| keep[*i]).enumerate() {
        o.raw(if n > 0 { "," } else { "" }).int(i as i64);
    }
    o.raw("],\"formula\":").str(&fmt_ion(&f, z));
    o.raw(",\"mass\":").num(mzlab_core::json::round(mass, 4));
    o.raw(",\"mz\":")
        .num(mzlab_core::json::round(mz_of(mass, z), 4));
    if z != 0 {
        o.raw(",\"charge\":").int(z as i64);
    }
    let electrons: i64 = f
        .iter()
        .map(|(e, n)| {
            super::labels::z_of(e.trim_start_matches(|c: char| c.is_ascii_digit())) * *n as i64
        })
        .sum::<i64>()
        - z as i64;
    if electrons % 2 != 0 {
        o.raw(",\"odd\":true");
    }
    o.raw("}");
}

/// `frag/1`: the cuts of a molfile as `{"cuts":[{"a","b","order","kind","sides":[{atoms,formula,mass,mz},..]}]}`. `a`, `b` are atom positions of the
/// file (0-based); with both >= 0 only the bond between them, otherwise every bond outside the rings. A ring bond gives `error.grafo.ring`.
pub fn fragments_json(molfile: &str, a: i32, b: i32) -> Result<String> {
    cuts_json(&Mol::from_molfile(molfile)?, a, b)
}

fn cuts_json(m: &Mol, a: i32, b: i32) -> Result<String> {
    let on_ring = m.ring_bonds();
    let one = a >= 0 && b >= 0;
    let ks: Vec<usize> = (0..m.bonds.len())
        .filter(|k| {
            let bd = &m.bonds[*k];
            !one || (bd.a as i32, bd.b as i32) == (a, b) || (bd.a as i32, bd.b as i32) == (b, a)
        })
        .collect();
    if one && ks.is_empty() {
        return Err(Error::new("error.grafo.cut.bond"));
    }
    if one && on_ring[ks[0]] {
        return Err(Error::new("error.grafo.ring"));
    }
    let mut o = Out::default();
    o.raw("{\"format\":\"frag/1\",\"cuts\":[");
    let mut first = true;
    for k in ks.into_iter().filter(|k| !on_ring[*k]) {
        let bd = m.bonds[k];
        let h = if bd.order == 1.5 { 1 } else { bd.order as u64 };
        o.raw(if first { "" } else { "," });
        first = false;
        o.raw("{\"a\":")
            .int(bd.a as i64)
            .raw(",\"b\":")
            .int(bd.b as i64);
        o.raw(",\"order\":")
            .num(bd.order as f64)
            .raw(",\"kind\":")
            .str(hydrolysable(m, k));
        o.raw(",\"sides\":[");
        side_json(&mut o, m, &reach(m, bd.a, k), h);
        o.raw(",");
        side_json(&mut o, m, &reach(m, bd.b, k), h);
        o.raw("]}");
    }
    o.raw("]}");
    Ok(o.0)
}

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
    for tok in glued
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
    {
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

/// The delta written back in the same order, one signed Hill formula per term: «+O -H2».
pub fn fmt_delta(d: &[(i64, Formula)]) -> String {
    d.iter()
        .map(|(s, f)| format!("{}{}", if *s > 0 { "+" } else { "-" }, elements::fmt(f)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `f` plus the delta; an element that would go below zero gives `error.grafo.delta.neg`.
pub fn apply_delta(f: &Formula, d: &[(i64, Formula)]) -> Result<Formula> {
    let mut acc: Vec<(String, i64)> = f.iter().map(|(e, n)| (e.clone(), *n as i64)).collect();
    for (s, g) in d {
        for (e, n) in g {
            match acc.iter_mut().find(|(x, _)| x == e) {
                Some(x) => x.1 += s * *n as i64,
                None => acc.push((e.clone(), s * *n as i64)),
            }
        }
    }
    if let Some((e, _)) = acc.iter().find(|(_, n)| *n < 0) {
        return Err(Error::new("error.grafo.delta.neg").with("element", e));
    }
    Ok(acc
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(e, n)| (e, n as u64))
        .collect())
}

/// `parz/1`: a partial structure (a drawn piece whose exact position of a change is unknown) as `{"format","formula","mass","mz","delta","level":"3b"}`:
/// the formula of the molfile plus the delta, its neutral mass and the m/z of [M+H]+. Level 3b of Schymanski: a generic class with many plausible isomers, never one structure.
pub fn partial_json(molfile: &str, delta: &str) -> Result<String> {
    partial_of(&Mol::from_molfile(molfile)?, delta)
}

fn partial_of(m: &Mol, delta: &str) -> Result<String> {
    let d = parse_delta(delta)?;
    let f = apply_delta(&m.formula(), &d)?;
    let mass = elements::mass(&f);
    let z: i32 = m.atoms.iter().map(|a| a.charge).sum();
    let mz = mz_of(mass, z);
    let mut o = Out::default();
    o.raw("{\"format\":\"parz/1\",\"formula\":")
        .str(&fmt_ion(&f, z));
    o.raw(",\"mass\":").num(mzlab_core::json::round(mass, 4));
    o.raw(",\"mz\":").num(mzlab_core::json::round(mz, 4));
    o.raw(",\"delta\":")
        .str(&fmt_delta(&d))
        .raw(",\"level\":\"3b\"}");
    Ok(o.0)
}

/// `fragments_json` for a `mol/1` record (feature `record`): atoms are the record's, bonds are sorted by atom pair (so the cuts come in that order),
/// aromaticity is perceived from the Kekulé form.
#[cfg(feature = "record")]
pub fn fragments_record_json(rec: &mzlab_mol::Mol, a: i32, b: i32) -> Result<String> {
    cuts_json(&Mol::from_record(rec, true)?, a, b)
}

/// `partial_json` for a `mol/1` record (feature `record`).
#[cfg(feature = "record")]
pub fn partial_record_json(rec: &mzlab_mol::Mol, delta: &str) -> Result<String> {
    partial_of(&Mol::from_record(rec, true)?, delta)
}

#[cfg(test)]
mod molfile_tests {
    use super::*;
    use crate::chem::graph::Mol;

    const ETHANOL: &str = "\n  qqq\n\n  3  2  0  0  0  0  0  0  0  0999 V2000\n    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0\n    1.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0\n    2.0000    0.0000    0.0000 O   0  0  0  0  0  0  0  0  0  0  0  0\n  1  2  1  0  0  0  0\n  2  3  1  0  0  0  0\nM  END";

    #[test]
    fn ethanol_molfile_matches_smiles() {
        let m = Mol::from_molfile(ETHANOL).unwrap();
        assert_eq!(
            elements::fmt(&m.formula()),
            elements::fmt(&Mol::parse("CCO").unwrap().formula())
        );
    }

    #[test]
    fn cut_gives_two_sides() {
        let j = fragments_json(ETHANOL, 1, 2).unwrap();
        assert!(j.contains("\"formula\":\"C2H6\""), "{j}");
        assert!(j.contains("\"formula\":\"H2O\""), "{j}");
        assert!(j.contains("\"mz\":19.0178"), "{j}");
        assert!(!j.contains("odd"), "{j}");
    }

    #[test]
    fn radical_side_is_odd() {
        // CH3-CH•-OH: the C-C cut leaves CH4 and the radical CH3O, whose [F+H]+ CH4O+• is an odd-electron ion
        let m = ETHANOL.replace("M  END", "M  RAD  1   2   2\nM  END");
        let j = fragments_json(&m, 0, 1).unwrap();
        assert!(
            j.contains("\"formula\":\"CH4\",\"mass\":16.0313,\"mz\":17.0386}"),
            "{j}"
        );
        assert!(
            j.contains("\"formula\":\"CH3O\",\"mass\":31.0184,\"mz\":32.0257,\"odd\":true}"),
            "{j}"
        );
    }

    #[test]
    fn delta_parses_and_applies() {
        let d = parse_delta(" +O -H2 ").unwrap();
        assert_eq!(fmt_delta(&d), "+O -H2");
        assert_eq!(fmt_delta(&parse_delta("+O-H2").unwrap()), "+O -H2");
        assert!(parse_delta("").unwrap().is_empty());
        assert_eq!(
            parse_delta("O").unwrap_err().key,
            "error.grafo.delta.radical"
        );
        assert_eq!(parse_delta("+Xx").unwrap_err().key, "error.grafo.delta");
        let j = partial_json(ETHANOL, "+O -H2").unwrap();
        assert!(j.contains("\"formula\":\"C2H4O2\""), "{j}");
        assert!(
            j.contains("\"level\":\"3b\"") && j.contains("\"delta\":\"+O -H2\""),
            "{j}"
        );
        assert_eq!(
            partial_json(ETHANOL, "-N").unwrap_err().key,
            "error.grafo.delta.neg"
        );
    }
}
