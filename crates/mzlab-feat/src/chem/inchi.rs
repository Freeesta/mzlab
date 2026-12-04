//! The InChI reader of `mol draw` and `parent/1`: the main layer (formula, connectivity `/c`, hydrogens `/h`, charge `/q` and `/p`) of an
//! `InChI=1S/...` text becomes a SMILES. The text has no bond orders, so they are inferred from the hydrogen counts and the valences;
//! every inference goes to the `choices`, the layers that are not read (stereo, isotopes, fixed H, reconnected) to the `warnings`.

use mzlab_core::error::Result;

use super::draw::{from_smiles, note, Drawn};
use super::inchi_layers::{fail, read_layers, Edge, Layers};
use crate::sortc::SortC;

/// The valences an element can show with a charge (lowest first).
fn valences(el: &str, charge: i32) -> &'static [i32] {
    match (el, charge) {
        ("C" | "Si" | "Ge", 0) => &[4],
        ("C" | "Si", _) => &[3],
        ("N", 0) => &[3, 5],
        ("N", 1) => &[4],
        ("N", -1) => &[2],
        ("P" | "As", 0) => &[3, 5],
        ("P" | "As", 1) => &[4],
        ("P" | "As", -1) => &[2],
        ("O", 0) => &[2],
        ("O", 1) => &[3],
        ("O", -1) => &[1],
        ("S" | "Se", 0) => &[2, 4, 6],
        ("S" | "Se", 1) => &[3, 5],
        ("S" | "Se", -1) => &[1, 3],
        ("B", 0) => &[3],
        ("B", -1) => &[4],
        ("F", 0) => &[1],
        ("Cl" | "Br" | "I", 0) => &[1, 3, 5],
        ("F" | "Cl" | "Br" | "I", -1) => &[0],
        _ => &[],
    }
}

/// Bond-order search: `rem[a]` is the valence still to place on atom `a` as extra bond orders; each bond takes 0, 1 or 2 extra.
struct Search<'a> {
    bonds: &'a [Edge],
    last: Vec<usize>,
    rem: Vec<i32>,
    extra: Vec<i32>,
    budget: u32,
}

impl Search<'_> {
    fn go(&mut self, e: usize) -> bool {
        if self.budget == 0 {
            return false;
        }
        self.budget -= 1;
        let Some(&(a, b)) = self.bonds.get(e) else {
            return self.rem.iter().all(|r| *r == 0);
        };
        for x in (0..=self.rem[a].min(self.rem[b]).min(2)).rev() {
            self.rem[a] -= x;
            self.rem[b] -= x;
            // an atom whose last bond is this one must be done
            let ok =
                (self.last[a] != e || self.rem[a] == 0) && (self.last[b] != e || self.rem[b] == 0);
            if ok {
                self.extra[e] = x;
                if self.go(e + 1) {
                    return true;
                }
            }
            self.rem[a] += x;
            self.rem[b] += x;
        }
        false
    }
}

/// Orders for the bonds given the hydrogens `h` and the charges `q` of the atoms, or `None`.
fn orders(el: &[String], bonds: &[Edge], h: &[u32], q: &[i32]) -> Option<Vec<i32>> {
    let n = el.len();
    let mut deg = vec![0i32; n];
    let mut last = vec![usize::MAX; n];
    for (i, &(a, b)) in bonds.iter().enumerate() {
        deg[a] += 1;
        deg[b] += 1;
        last[a] = i;
        last[b] = i;
    }
    let base: Vec<i32> = (0..n).map(|a| deg[a] + h[a] as i32).collect();
    let opts: Vec<Vec<i32>> = (0..n)
        .map(|a| {
            valences(&el[a], q[a])
                .iter()
                .map(|v| v - base[a])
                .filter(|e| *e >= 0)
                .collect()
        })
        .collect();
    if opts.iter().any(Vec::is_empty) {
        return None;
    }
    let mut pick = vec![0usize; n];
    // hypervalent atoms (P, S, I...) are tried at the lowest valence first
    loop {
        let rem: Vec<i32> = (0..n).map(|a| opts[a][pick[a]]).collect();
        let mut s = Search {
            bonds,
            last: last.clone(),
            rem,
            extra: vec![0; bonds.len()],
            budget: 400_000,
        };
        if (0..n).all(|a| last[a] != usize::MAX || s.rem[a] == 0) && s.go(0) {
            return Some(s.extra.iter().map(|x| x + 1).collect());
        }
        let mut a = 0;
        while a < n {
            pick[a] += 1;
            if pick[a] < opts[a].len() {
                break;
            }
            pick[a] = 0;
            a += 1;
        }
        if a == n {
            return None;
        }
    }
}

/// Every way to choose `k` of `list` (in order).
fn choose(list: &[usize], k: usize, f: &mut dyn FnMut(&[usize]) -> bool) -> bool {
    fn rec(
        list: &[usize],
        k: usize,
        at: usize,
        cur: &mut Vec<usize>,
        f: &mut dyn FnMut(&[usize]) -> bool,
    ) -> bool {
        if cur.len() == k {
            return f(cur);
        }
        for i in at..list.len() {
            cur.push(list[i]);
            if rec(list, k, i + 1, cur, f) {
                return true;
            }
            cur.pop();
        }
        false
    }
    rec(list, k, 0, &mut Vec::new(), f)
}

/// Hydrogens, charges and bond orders of a solution.
type Solved = (Vec<u32>, Vec<i32>, Vec<i32>);

/// The atoms that can carry the charge, the likeliest first (an N or P for a positive charge, an O or S for a negative one).
fn charge_pool(l: &Layers) -> Vec<usize> {
    let rank = |a: &usize| match (l.el[*a].as_str(), l.charge > 0) {
        ("N" | "P", true) | ("O" | "S", false) => 0,
        ("O" | "S", true) | ("N", false) => 1,
        _ => 2,
    };
    let mut v: Vec<usize> = (0..l.el.len())
        .filter(|a| !valences(&l.el[*a], l.charge.signum()).is_empty())
        .collect();
    v.sortc_by_key(|a| (rank(a), *a));
    v
}

/// Every placement of the mobile hydrogens on the fixed ones (bounded), in the order of the atoms of each group.
fn placements(l: &Layers) -> Vec<Vec<u32>> {
    let mut all: Vec<Vec<u32>> = vec![l.h.clone()];
    for (cnt, atoms) in &l.mobile {
        let mut next = Vec::new();
        choose(atoms, *cnt as usize, &mut |pick| {
            for h in &all {
                let mut h2 = h.clone();
                pick.iter().for_each(|a| h2[*a] += 1);
                next.push(h2);
            }
            next.len() > 2000
        });
        all = next;
    }
    all
}

/// Adds (`delta` > 0) or removes (`delta` < 0) protons, one per charged atom in turn; `false` when the atoms cannot take them all.
fn move_protons(h: &mut [u32], pick: &[usize], delta: i64) -> bool {
    let mut left = delta.abs();
    for &a in pick {
        if left == 0 {
            break;
        }
        if delta > 0 {
            h[a] += 1;
        } else if h[a] > 0 {
            h[a] -= 1;
        } else {
            continue;
        }
        left -= 1;
    }
    left == 0
}

/// Places the mobile hydrogens, then the charges, trying the atoms in order; returns `(h, q, orders)` of the first that works.
fn solve(l: &Layers) -> Result<Solved> {
    let n = l.el.len();
    let k = l.charge.unsigned_abs() as usize;
    if k > 4 {
        return Err(fail("a charge beyond 4 is not placed"));
    }
    // hydrogens the formula has beyond the layers (a proton added or removed) are tied to the charged atoms
    let total = l.h.iter().sum::<u32>() + l.mobile.iter().map(|g| g.0).sum::<u32>();
    let extra_h = l.formula_h as i64 - total as i64;
    if (extra_h != 0 && l.charge == 0) || extra_h.unsigned_abs() as usize > k + 4 {
        return Err(fail(
            "the hydrogens of the layers do not add up to the formula",
        ));
    }
    let (pool, sign, mut tries) = (charge_pool(l), l.charge.signum(), 0u32);
    for h in placements(l) {
        let mut found: Option<Solved> = None;
        choose(&pool, k, &mut |pick| {
            tries += 1;
            let (mut q, mut h2) = (vec![0i32; n], h.clone());
            pick.iter().for_each(|&a| q[a] = sign);
            if !move_protons(&mut h2, pick, extra_h) {
                return false;
            }
            found = orders(&l.el, &l.bonds, &h2, &q).map(|o| (h2, q, o));
            found.is_some() || tries > 6000
        });
        if found.is_some() {
            return found.ok_or_else(|| fail("no bond orders fit"));
        }
    }
    Err(fail("no bond orders fit the hydrogens and the charge"))
}

fn symbol(el: &str, h: u32, q: i32) -> String {
    let hs = match h {
        0 => String::new(),
        1 => "H".into(),
        n => format!("H{n}"),
    };
    let cs = match q {
        0 => String::new(),
        1 => "+".into(),
        -1 => "-".into(),
        n if n > 0 => format!("+{n}"),
        n => format!("{n}"),
    };
    format!("[{el}{hs}{cs}]")
}

/// The walk that writes a SMILES: the bond list as adjacency, the tree edges of a depth-first search, and the ring-closure numbers in use.
struct Writer<'a> {
    text: Vec<String>,
    ord: &'a [i32],
    adj: Vec<Vec<(usize, usize)>>,
    tree: Vec<bool>,
    kids: Vec<Vec<(usize, usize)>>,
    seen: Vec<bool>,
    done: Vec<bool>,
    ids: Vec<Option<usize>>,
    used: Vec<bool>,
    s: String,
}

impl Writer<'_> {
    /// Tree children in visit order; every other edge closes a ring.
    fn dfs(&mut self, a: usize) {
        self.seen[a] = true;
        for i in 0..self.adj[a].len() {
            let (b, e) = self.adj[a][i];
            if !self.seen[b] {
                self.tree[e] = true;
                self.kids[a].push((b, e));
                self.dfs(b);
            }
        }
    }

    fn bond(&self, e: usize) -> &'static str {
        match self.ord[e] {
            2 => "=",
            3 => "#",
            _ => "",
        }
    }

    /// The atom, its ring closures (closings free their number first, then openings take the lowest free one), then the branches.
    fn go(&mut self, a: usize) {
        self.done[a] = true;
        self.s.push_str(&self.text[a].clone());
        let label = |id: usize| {
            if id < 10 {
                id.to_string()
            } else {
                format!("%{id}")
            }
        };
        for i in 0..self.adj[a].len() {
            let (b, e) = self.adj[a][i];
            if !self.tree[e] && self.done[b] && self.ids[e].is_some() {
                let id = self.ids[e].take().unwrap_or(1);
                self.s.push_str(&label(id));
                self.used[id] = false;
            }
        }
        for i in 0..self.adj[a].len() {
            let (b, e) = self.adj[a][i];
            if !self.tree[e] && !self.done[b] && self.ids[e].is_none() {
                let id = (1..100).find(|i| !self.used[*i]).unwrap_or(99);
                self.used[id] = true;
                self.ids[e] = Some(id);
                self.s.push_str(self.bond(e));
                self.s.push_str(&label(id));
            }
        }
        let k = self.kids[a].clone();
        for (j, (b, e)) in k.iter().enumerate() {
            let paren = j + 1 < k.len();
            if paren {
                self.s.push('(');
            }
            self.s.push_str(self.bond(*e));
            self.go(*b);
            if paren {
                self.s.push(')');
            }
        }
    }
}

/// SMILES text from the atoms, bonds and orders: a depth-first walk, ring closures numbered from 1 and reused after they close.
fn write(el: &[String], h: &[u32], q: &[i32], bonds: &[Edge], ord: &[i32]) -> String {
    let n = el.len();
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (i, &(a, b)) in bonds.iter().enumerate() {
        adj[a].push((b, i));
        adj[b].push((a, i));
    }
    let mut w = Writer {
        text: (0..n).map(|a| symbol(&el[a], h[a], q[a])).collect(),
        ord,
        adj,
        tree: vec![false; bonds.len()],
        kids: vec![Vec::new(); n],
        seen: vec![false; n],
        done: vec![false; n],
        ids: vec![None; bonds.len()],
        used: vec![false; 100],
        s: String::new(),
    };
    for a in 0..n {
        if !w.seen[a] {
            w.dfs(a);
        }
    }
    for a in 0..n {
        if !w.done[a] {
            if !w.s.is_empty() {
                w.s.push('.');
            }
            w.go(a);
        }
    }
    w.s
}

/// A pasted `InChI=1S/...` text drawn like any structure: the SMILES written from its main layer, with the choices and what was not read.
pub(super) fn from_inchi(text: &str) -> Result<Drawn> {
    let l = read_layers(text)?;
    let (h, q, ord) = solve(&l)?;
    let smiles = write(&l.el, &h, &q, &l.bonds, &ord);
    let mut d = from_smiles(&smiles)?;
    d.kind = "inchi";
    d.choices.push(note(
        "inchi_read",
        format!(
            "main layer, {} heavy atoms, {} bonds",
            l.el.len(),
            l.bonds.len()
        ),
    ));
    let doubles = ord.iter().filter(|o| **o > 1).count();
    d.choices.push(note(
        "inchi_bond_orders",
        format!("inferred from the hydrogens and valences ({doubles} multiple bonds)"),
    ));
    if !l.mobile.is_empty() {
        d.choices.push(note(
            "inchi_mobile_h",
            "mobile hydrogens placed on the first atoms that fit",
        ));
    }
    if l.charge != 0 {
        d.choices.push(note(
            "inchi_charge",
            format!("net charge {} placed on the first atoms that fit", l.charge),
        ));
    }
    d.choices.push(note("inchi_smiles", smiles));
    if !l.unread.is_empty() {
        let mut u = l.unread.clone();
        u.dedup();
        d.warnings.push(note(
            "inchi_layers_not_read",
            u.iter()
                .map(|c| format!("/{c}"))
                .collect::<Vec<_>>()
                .join(" "),
        ));
    }
    Ok(d)
}

#[cfg(test)]
#[path = "inchi_tests.rs"]
mod tests;
