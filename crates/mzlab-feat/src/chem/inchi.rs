//! The InChI reader of `mol draw` and `parent/1`: the main layer (formula, connectivity `/c`, hydrogens `/h`, charge `/q` and `/p`) of an
//! `InChI=1S/...` text becomes a SMILES. The text has no bond orders, so they are inferred from the hydrogen counts and the valences;
//! every inference goes to the `choices`, the layers that are not read (stereo, isotopes, fixed H, reconnected) to the `warnings`.

use mzlab_core::error::Result;

use super::draw::{from_smiles, note, Drawn};
use super::inchi_layers::{fail, read_layers, Edge, Layers};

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

/// Places the mobile hydrogens, then the charges, trying the atoms in order; returns `(h, q, orders)` of the first that works.
fn solve(l: &Layers) -> Result<Solved> {
    let n = l.el.len();
    let mut tries = 0u32;
    let mut found: Option<Solved> = None;
    let charge_pool: Vec<usize> = {
        let rank = |a: &usize| match (l.el[*a].as_str(), l.charge > 0) {
            ("N" | "P", true) | ("O" | "S", false) => 0,
            ("O" | "S", true) | ("N", false) => 1,
            _ => 2,
        };
        let mut v: Vec<usize> = (0..n)
            .filter(|a| !valences(&l.el[*a], l.charge.signum()).is_empty())
            .collect();
        v.sort_by_key(|a| (rank(a), *a));
        v
    };
    let k = l.charge.unsigned_abs() as usize;
    if k > 4 {
        return Err(fail("a charge beyond 4 is not placed"));
    }
    // the mobile groups: each hands out its hydrogens in turn; `/p-k` removes hydrogens from the groups first (the atom of the group that is charged)
    let fixed: u32 = l.h.iter().sum();
    let mob: u32 = l.mobile.iter().map(|g| g.0).sum();
    let total = fixed + mob;
    // hydrogens the formula has beyond the layer (a proton added) go to the atoms of the charge pool
    let extra_h = l.formula_h as i64 - total as i64;
    if extra_h != 0 && l.charge == 0 {
        return Err(fail(
            "the hydrogens of the layers do not add up to the formula",
        ));
    }
    if l.charge != 0 && extra_h.unsigned_abs() as usize > k + 4 {
        return Err(fail(
            "the hydrogens of the layers do not add up to the formula",
        ));
    }
    // expand the mobile groups into every placement (bounded), then every charge placement
    let mut placements: Vec<Vec<u32>> = vec![l.h.clone()];
    for (cnt, atoms) in &l.mobile {
        let mut next = Vec::new();
        choose(atoms, *cnt as usize, &mut |pick| {
            for h in &placements {
                let mut h2 = h.clone();
                pick.iter().for_each(|a| h2[*a] += 1);
                next.push(h2);
            }
            next.len() > 2000
        });
        placements = next;
    }
    for h in placements {
        let mut result: Option<(Vec<i32>, Vec<u32>, Vec<i32>)> = None;
        let sign = l.charge.signum();
        // charge atoms: for a positive charge from `/p+` the proton lands on the charged atom; for a negative one it leaves a hydrogen of it
        choose(&charge_pool, k, &mut |pick| {
            tries += 1;
            let mut q = vec![0i32; n];
            let mut h2 = h.clone();
            for &a in pick {
                q[a] = sign;
            }
            let delta = extra_h;
            if delta > 0 {
                // protons added: one per charged atom first
                let mut left = delta;
                for &a in pick {
                    if left > 0 {
                        h2[a] += 1;
                        left -= 1;
                    }
                }
                if left > 0 {
                    return false;
                }
            } else if delta < 0 {
                let mut left = -delta;
                for &a in pick {
                    if left > 0 && h2[a] > 0 {
                        h2[a] -= 1;
                        left -= 1;
                    }
                }
                if left > 0 {
                    return false;
                }
            }
            if let Some(o) = orders(&l.el, &l.bonds, &h2, &q) {
                result = Some((q, h2, o));
                return true;
            }
            tries > 6000
        });
        if k == 0 {
            if let Some(o) = orders(&l.el, &l.bonds, &h, &vec![0; n]) {
                found = Some((h, vec![0; n], o));
                break;
            }
        } else if let Some((q, h2, o)) = result {
            found = Some((h2, q, o));
            break;
        }
    }
    found.ok_or_else(|| fail("no bond orders fit the hydrogens and the charge"))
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

/// SMILES text from the atoms, bonds and orders: a depth-first walk, ring closures numbered from 1 and reused after they close.
fn write(el: &[String], h: &[u32], q: &[i32], bonds: &[Edge], ord: &[i32]) -> String {
    let n = el.len();
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (i, &(a, b)) in bonds.iter().enumerate() {
        adj[a].push((b, i));
        adj[b].push((a, i));
    }
    // pass 1: tree children in visit order, and the closing edges
    let (mut seen, mut tree, mut kids) = (
        vec![false; n],
        vec![false; bonds.len()],
        vec![Vec::new(); n],
    );
    let mut roots = Vec::new();
    fn dfs(
        a: usize,
        adj: &[Vec<(usize, usize)>],
        seen: &mut [bool],
        tree: &mut [bool],
        kids: &mut [Vec<(usize, usize)>],
    ) {
        seen[a] = true;
        for &(b, e) in &adj[a] {
            if !seen[b] {
                tree[e] = true;
                kids[a].push((b, e));
                dfs(b, adj, seen, tree, kids);
            }
        }
    }
    for a in 0..n {
        if !seen[a] {
            roots.push(a);
            dfs(a, &adj, &mut seen, &mut tree, &mut kids);
        }
    }
    let order_of = |e: usize| match ord[e] {
        2 => "=",
        3 => "#",
        _ => "",
    };
    let (mut ids, mut used): (Vec<Option<usize>>, Vec<bool>) =
        (vec![None; bonds.len()], vec![false; 100]);
    let mut done = vec![false; n];
    struct W<'a> {
        s: String,
        adj: &'a [Vec<(usize, usize)>],
        kids: &'a [Vec<(usize, usize)>],
        tree: &'a [bool],
    }
    let mut w = W {
        s: String::new(),
        adj: &adj,
        kids: &kids,
        tree: &tree,
    };
    #[allow(clippy::too_many_arguments)]
    fn go(
        w: &mut W,
        a: usize,
        text: &dyn Fn(usize) -> String,
        ord: &dyn Fn(usize) -> &'static str,
        ids: &mut [Option<usize>],
        used: &mut [bool],
        done: &mut [bool],
    ) {
        done[a] = true;
        w.s.push_str(&text(a));
        let label = |id: usize| {
            if id < 10 {
                id.to_string()
            } else {
                format!("%{id}")
            }
        };
        // closings first (their id is freed), then openings
        for &(b, e) in &w.adj[a] {
            if !w.tree[e] && done[b] && ids[e].is_some() {
                let id = ids[e].take().unwrap_or(1);
                w.s.push_str(&label(id));
                used[id] = false;
            }
        }
        for &(b, e) in &w.adj[a] {
            if !w.tree[e] && !done[b] && ids[e].is_none() {
                let id = (1..100).find(|i| !used[*i]).unwrap_or(99);
                used[id] = true;
                ids[e] = Some(id);
                w.s.push_str(ord(e));
                w.s.push_str(&label(id));
            }
        }
        let k = w.kids[a].clone();
        for (j, (b, e)) in k.iter().enumerate() {
            let last = j + 1 == k.len();
            if !last {
                w.s.push('(');
            }
            w.s.push_str(ord(*e));
            go(w, *b, text, ord, ids, used, done);
            if !last {
                w.s.push(')');
            }
        }
    }
    let text = |a: usize| symbol(&el[a], h[a], q[a]);
    for (i, r) in roots.iter().enumerate() {
        if i > 0 {
            w.s.push('.');
        }
        go(&mut w, *r, &text, &order_of, &mut ids, &mut used, &mut done);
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
