//! Ion identity edges over the correlated pairs, and the groups the isotope and identity edges make. An ion identity edge is two species of the
//! library giving one neutral mass. Each row keeps the species most of its partners agree on (ties: library order), as the IIN of mzmine resolves
//! conflicts; a pair left with no edge by those ties keeps its reading that best fits the isotope charges (`untie`). The isotope edges are in `iso.rs`.

use super::ions::Ion;
use super::pairs::Corr;
use super::{Edge, EdgeKind, Params};
use crate::table::Aligned;

pub fn tol(p: &Params, mz: f64) -> f64 {
    (p.ppm * 1e-6 * mz).max(p.mz_abs)
}

/// One candidate ion identity edge: the species of `a` and of `b` (indices into the list) that give one neutral mass.
struct Cand {
    a: usize,
    b: usize,
    ia: usize,
    ib: usize,
    r: f64,
}

fn fits(ion: &Ion, charge: i8) -> bool {
    charge <= 1 || ion.z.unsigned_abs() as i8 == charge
}

fn candidates(t: &Aligned, p: &Params, corr: &[Corr], iso: &[u8], charge: &[i8]) -> Vec<Cand> {
    let mut out = Vec::new();
    for c in corr.iter().filter(|c| iso[c.a] == 0 && iso[c.b] == 0) {
        for (ia, x) in p
            .ions
            .iter()
            .enumerate()
            .filter(|(_, x)| fits(x, charge[c.a]))
        {
            for (ib, y) in p
                .ions
                .iter()
                .enumerate()
                .filter(|(_, y)| fits(y, charge[c.b]))
            {
                let (ma, mb) = (x.neutral(t.mz[c.a]), y.neutral(t.mz[c.b]));
                if ia != ib && ma > 0.0 && (ma - mb).abs() <= tol(p, ma.max(mb)) {
                    out.push(Cand {
                        a: c.a,
                        b: c.b,
                        ia,
                        ib,
                        r: c.r,
                    });
                }
            }
        }
    }
    out
}

/// The species of each row with most partners (ties: library order), and that count.
fn picks(support: &[u32], n: usize, ni: usize) -> (Vec<Option<usize>>, Vec<u32>) {
    let mut top = vec![0u32; n];
    let pick = (0..n)
        .map(|r| {
            let s = &support[r * ni..(r + 1) * ni];
            top[r] = s.iter().copied().max().unwrap_or(0);
            (0..ni).find(|&k| s[k] > 0 && s[k] == top[r])
        })
        .collect();
    (pick, top)
}

/// Why a tied pair kept its reading: how many of its ends have the charge of their isotope envelope, then the lower charge.
fn rank(p: &Params, charge: &[i8], c: &Cand) -> (u8, i8) {
    let (x, y) = (p.ions[c.ia], p.ions[c.ib]);
    let agree =
        |ion: &Ion, r: usize| u8::from(charge[r] > 0 && ion.z.unsigned_abs() as i8 == charge[r]);
    (
        2 - agree(&x, c.a) - agree(&y, c.b),
        (x.z.unsigned_abs() + y.z.unsigned_abs()) as i8,
    )
}

/// Pairs that keep no edge though each end has a reading among its best-supported species (a monomer and its dimer read `[M+H]+`/`[2M+H]+` or
/// `[M+2H]2+`/`[M+H]+`): the reading with the best `rank` is kept when its rows are still free, so the pair keeps one consistent edge. Returns the
/// note suffix of each rescued candidate (index into `cands`).
fn untie(
    p: &Params,
    cands: &[Cand],
    charge: &[i8],
    support: &[u32],
    top: &[u32],
    pick: &mut [Option<usize>],
) -> Vec<(usize, String)> {
    let ni = p.ions.len();
    let kept =
        |pick: &[Option<usize>], c: &Cand| pick[c.a] == Some(c.ia) && pick[c.b] == Some(c.ib);
    let mut fixed = vec![false; pick.len()];
    for c in cands.iter().filter(|c| kept(pick, c)) {
        (fixed[c.a], fixed[c.b]) = (true, true);
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < cands.len() {
        // the candidates of one pair are consecutive
        let j = i + cands[i..]
            .iter()
            .take_while(|c| (c.a, c.b) == (cands[i].a, cands[i].b))
            .count();
        let pair = &cands[i..j];
        let free =
            |r: usize, k: usize| support[r * ni + k] == top[r] && (!fixed[r] || pick[r] == Some(k));
        if !pair.iter().any(|c| kept(pick, c)) {
            let best = (i..j)
                .filter(|&k| free(cands[k].a, cands[k].ia) && free(cands[k].b, cands[k].ib))
                .min_by_key(|&k| (rank(p, charge, &cands[k]), k));
            if let Some(k) = best {
                let c = &cands[k];
                let others: Vec<String> = pair
                    .iter()
                    .filter(|o| (o.ia, o.ib) != (c.ia, c.ib))
                    .map(|o| format!("{} {}", p.ions[o.ia].name, p.ions[o.ib].name))
                    .collect();
                let (r, alt) = (
                    rank(p, charge, c),
                    pair.iter()
                        .filter(|o| (o.ia, o.ib) != (c.ia, c.ib))
                        .map(|o| rank(p, charge, o))
                        .min(),
                );
                let why = match alt {
                    Some(a) if a.0 > r.0 => "its charges match the isotope envelopes",
                    Some(a) if a.1 > r.1 => "lower charge",
                    _ => "library order",
                };
                (pick[c.a], pick[c.b]) = (Some(c.ia), Some(c.ib));
                (fixed[c.a], fixed[c.b]) = (true, true);
                if !others.is_empty() {
                    out.push((k, format!(" or {}: kept, {why}", others.join(" or "))));
                }
            }
        }
        i = j;
    }
    out
}

/// Ion identity edges: the species of each row is the one with most partners (ties: library order, then `untie` per pair); an edge stays when both
/// ends keep its species.
pub fn identities(
    t: &Aligned,
    p: &Params,
    corr: &[Corr],
    iso: &[u8],
    charge: &[i8],
    ion: &mut [Option<usize>],
    neutral: &mut [f64],
) -> Vec<Edge> {
    let cands = candidates(t, p, corr, iso, charge);
    let ni = p.ions.len();
    let mut support = vec![0u32; t.len() * ni];
    for c in &cands {
        support[c.a * ni + c.ia] += 1;
        support[c.b * ni + c.ib] += 1;
    }
    let (mut pick, top) = picks(&support, t.len(), ni);
    let tied = untie(p, &cands, charge, &support, &top, &mut pick);
    let mut edges = Vec::new();
    for (k, c) in cands
        .iter()
        .enumerate()
        .filter(|(_, c)| pick[c.a] == Some(c.ia) && pick[c.b] == Some(c.ib))
    {
        let (x, y) = (p.ions[c.ia], p.ions[c.ib]);
        ion[c.a] = Some(c.ia);
        ion[c.b] = Some(c.ib);
        neutral[c.a] = x.neutral(t.mz[c.a]);
        neutral[c.b] = y.neutral(t.mz[c.b]);
        let mut note = format!("{} {} dm={:.4}", x.name, y.name, t.mz[c.b] - t.mz[c.a]);
        // `untie` pushes in candidate order
        if let Ok(i) = tied.binary_search_by_key(&k, |x| x.0) {
            note += &tied[i].1;
        }
        edges.push(Edge {
            a: c.a,
            b: c.b,
            kind: EdgeKind::Ion,
            score: c.r,
            note,
        });
    }
    edges
}

/// Union-find roots; the group ids are numbered by the first row of each group (1-based).
pub fn components(n: usize, edges: impl Iterator<Item = (usize, usize)>) -> Vec<u32> {
    let mut up: Vec<usize> = (0..n).collect();
    fn root(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    for (a, b) in edges {
        let (ra, rb) = (root(&mut up, a), root(&mut up, b));
        if ra != rb {
            up[ra.max(rb)] = ra.min(rb);
        }
    }
    let mut id = vec![0u32; n];
    let mut next = 0u32;
    for i in 0..n {
        let r = root(&mut up, i);
        if r == i {
            next += 1;
            id[i] = next;
        } else {
            id[i] = id[r];
        }
    }
    id
}
