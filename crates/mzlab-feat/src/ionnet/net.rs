//! Ion identity edges over the correlated pairs, and the groups the isotope and identity edges make. An ion identity edge is two species of the
//! library giving one neutral mass. Each row keeps the species most of its partners agree on (ties: library order), as the IIN of mzmine resolves
//! conflicts. The isotope edges are in `iso.rs`.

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

/// Ion identity edges: the species of each row is the one with most partners (ties: library order); an edge stays when both ends keep its species.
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
    let pick: Vec<Option<usize>> = (0..t.len())
        .map(|r| {
            let s = &support[r * ni..(r + 1) * ni];
            (0..ni).fold(None, |acc: Option<usize>, k| match acc {
                Some(b) if s[b] >= s[k] => Some(b),
                _ if s[k] > 0 => Some(k),
                _ => acc,
            })
        })
        .collect();
    let mut edges = Vec::new();
    for c in cands
        .iter()
        .filter(|c| pick[c.a] == Some(c.ia) && pick[c.b] == Some(c.ib))
    {
        let (x, y) = (p.ions[c.ia], p.ions[c.ib]);
        ion[c.a] = Some(c.ia);
        ion[c.b] = Some(c.ib);
        neutral[c.a] = x.neutral(t.mz[c.a]);
        neutral[c.b] = y.neutral(t.mz[c.b]);
        let note = format!("{} {} dm={:.4}", x.name, y.name, t.mz[c.b] - t.mz[c.a]);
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
