//! The main layer of an `InChI=1S/...` text read into atoms, bonds, hydrogens and charge (`read_layers`); used by `inchi`.

use crate::sortc::SortC;
use mzlab_core::error::{Error, Result};

pub(super) type Edge = (usize, usize);

pub(super) fn fail(msg: impl ToString) -> Error {
    Error::new("err.mol.draw.inchi").with("message", msg)
}

/// What the main layer says: the elements in canonical order, the bonds, the fixed hydrogens, the mobile groups `(count, atoms)` and the charge.
#[derive(Default)]
pub(super) struct Layers {
    pub(super) el: Vec<String>,
    pub(super) bonds: Vec<Edge>,
    pub(super) h: Vec<u32>,
    pub(super) mobile: Vec<(u32, Vec<usize>)>,
    pub(super) charge: i32,
    pub(super) formula_h: u32,
    pub(super) unread: Vec<char>,
}

fn formula(t: &str, l: &mut Layers) -> Result<()> {
    let c: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '.' {
            i += 1;
            continue;
        }
        if !c[i].is_ascii_uppercase() {
            return Err(fail(
                "a formula with a multiplier or a stray character is not read",
            ));
        }
        let mut sym = c[i].to_string();
        i += 1;
        if i < c.len() && c[i].is_ascii_lowercase() {
            sym.push(c[i]);
            i += 1;
        }
        let s = i;
        while i < c.len() && c[i].is_ascii_digit() {
            i += 1;
        }
        let n: u32 = c[s..i].iter().collect::<String>().parse().unwrap_or(1);
        if sym == "H" {
            l.formula_h += n;
        } else {
            (0..n).for_each(|_| l.el.push(sym.clone()));
        }
        if l.el.len() > super::draw::MAX_ATOMS {
            return Err(Error::new("err.mol.draw.tooBig").with("max", super::draw::MAX_ATOMS));
        }
    }
    if l.el.is_empty() {
        return Err(fail("no heavy atom in the formula"));
    }
    l.h = vec![0; l.el.len()];
    Ok(())
}

struct Cursor<'a> {
    c: &'a [u8],
    i: usize,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.c.get(self.i).copied()
    }
    fn number(&mut self) -> Option<usize> {
        let s = self.i;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.i += 1;
        }
        std::str::from_utf8(&self.c[s..self.i]).ok()?.parse().ok()
    }
}

/// `1-2(3,4)5-6;7-8`: a chain; a branch group after an atom holds chains separated by commas; a number seen again closes a ring.
fn chain(
    k: &mut Cursor,
    prev: Option<usize>,
    n: usize,
    out: &mut Vec<Edge>,
    depth: usize,
) -> Result<()> {
    let bad = || fail("the connectivity layer is not well formed");
    let mut prev = prev;
    loop {
        let a = k.number().filter(|a| (1..=n).contains(a)).ok_or_else(bad)? - 1;
        if let Some(p) = prev {
            out.push((p, a));
        }
        prev = Some(a);
        if k.peek() == Some(b'(') {
            if depth > 400 {
                return Err(bad());
            }
            k.i += 1;
            loop {
                chain(k, prev, n, out, depth + 1)?;
                match k.peek() {
                    Some(b',' | b';') => k.i += 1,
                    Some(b')') => {
                        k.i += 1;
                        break;
                    }
                    _ => return Err(bad()),
                }
            }
        }
        if k.peek() == Some(b'-') {
            k.i += 1;
        }
        if !k.peek().is_some_and(|b| b.is_ascii_digit()) {
            return Ok(());
        }
    }
}

fn connectivity(t: &str, l: &mut Layers) -> Result<()> {
    let n = l.el.len();
    for part in t.split(';') {
        let mut k2 = Cursor {
            c: part.as_bytes(),
            i: 0,
        };
        if part.contains('*') {
            return Err(fail("a repeated component (2*...) is not read"));
        }
        if part.is_empty() {
            continue;
        }
        chain(&mut k2, None, n, &mut l.bonds, 0)?;
        if k2.i != part.len() {
            return Err(fail("the connectivity layer is not well formed"));
        }
    }
    for &(a, b) in &l.bonds {
        if a == b {
            return Err(fail("an atom bonded to itself"));
        }
    }
    l.bonds
        .iter_mut()
        .for_each(|e| *e = (e.0.min(e.1), e.0.max(e.1)));
    l.bonds.sortc_by_key(|e| *e);
    l.bonds.dedup();
    Ok(())
}

/// `1-3H3,5H,(H2,6,7)`: atoms (numbers and ranges, commas inside) then `H` and a count; a group in parentheses is mobile hydrogen.
fn hydrogens(t: &str, l: &mut Layers) -> Result<()> {
    let n = l.el.len();
    let bad = || fail("the hydrogen layer is not well formed");
    let mut k = Cursor {
        c: t.as_bytes(),
        i: 0,
    };
    let mut atoms: Vec<usize> = Vec::new();
    while k.i < k.c.len() {
        match k.peek() {
            Some(b'(') => {
                k.i += 1;
                if k.peek() != Some(b'H') {
                    return Err(bad());
                }
                k.i += 1;
                let cnt = k.number().unwrap_or(1) as u32;
                // a charge sign of the group is carried by /p, not here
                if matches!(k.peek(), Some(b'-' | b'+')) {
                    k.i += 1;
                    k.number();
                }
                let mut g = Vec::new();
                while k.peek() == Some(b',') {
                    k.i += 1;
                    let a = k.number().filter(|a| (1..=n).contains(a)).ok_or_else(bad)?;
                    g.push(a - 1);
                }
                if k.peek() != Some(b')') {
                    return Err(bad());
                }
                k.i += 1;
                l.mobile.push((cnt, g));
            }
            Some(b'H') => {
                k.i += 1;
                let cnt = k.number().unwrap_or(1) as u32;
                if atoms.is_empty() {
                    return Err(bad());
                }
                atoms.drain(..).for_each(|a| l.h[a] += cnt);
            }
            Some(b'0'..=b'9') => {
                let a = k.number().filter(|a| (1..=n).contains(a)).ok_or_else(bad)?;
                if k.peek() == Some(b'-') {
                    k.i += 1;
                    let b = k.number().filter(|b| (a..=n).contains(b)).ok_or_else(bad)?;
                    atoms.extend(a - 1..b);
                } else {
                    atoms.push(a - 1);
                }
            }
            Some(b',' | b';') => k.i += 1,
            _ => return Err(bad()),
        }
    }
    Ok(())
}

fn signed(t: &str) -> Result<i32> {
    t.split(';')
        .map(|p| {
            p.trim_start_matches('+')
                .parse::<i32>()
                .map_err(|_| fail("a charge layer is not a number"))
        })
        .sum()
}

pub(super) fn read_layers(text: &str) -> Result<Layers> {
    let body = text
        .strip_prefix("InChI=1S/")
        .ok_or_else(|| fail("only a standard InChI (InChI=1S/) is read"))?;
    let mut l = Layers::default();
    let mut parts = body.split('/');
    formula(parts.next().unwrap_or(""), &mut l)?;
    let mut p = 0;
    for part in parts {
        let (tag, rest) = part.split_at(part.chars().next().map_or(0, char::len_utf8));
        match tag {
            "c" => connectivity(rest, &mut l)?,
            "h" => hydrogens(rest, &mut l)?,
            "q" => l.charge += signed(rest)?,
            "p" => p += signed(rest)?,
            t => l.unread.extend(t.chars()),
        }
    }
    l.charge += p;
    // /p counts protons added (+) or removed (-) from the hydrogens of the neutral form
    l.formula_h = (l.formula_h as i64 + p as i64).max(0) as u32;
    Ok(l)
}
