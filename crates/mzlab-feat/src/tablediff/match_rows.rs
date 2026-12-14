//! The matching of `table diff`: rows of A and B are linked when both m/z (ppm, never below the Da floor) and RT agree, Q3 too on an MRM table;
//! the linked rows form groups (connected components), and the shape of a group gives its class. Rows left alone get a second chance at
//! `move_factor` times the tolerances: a pair that is each other's only partner there is `moved`. No group is ever cut by picking one partner.

use super::{row_area, Params};
use crate::aligned::{Aligned, CELL_NA};
use crate::sortc::SortC;

/// The class of a group; every row of both tables is in exactly one group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// One row of A, one of B, inside the tolerances.
    Kept,
    /// One row of A, one of B, each the other's only partner within `move_factor` times the tolerances.
    Moved,
    /// A row of B with no partner in A.
    Gained,
    /// A row of A with no partner in B.
    Lost,
    /// One row of A, two or more of B.
    Split,
    /// Two or more rows of A, one of B.
    Merged,
    /// Two or more rows on each side, linked together.
    Regrouped,
    /// A kept pair at the blank level in one table and not in the other (with `samples` only).
    BlankChanged,
}

pub const CLASSES: [Class; 8] = [
    Class::Kept,
    Class::Moved,
    Class::Gained,
    Class::Lost,
    Class::Split,
    Class::Merged,
    Class::Regrouped,
    Class::BlankChanged,
];

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Kept => "kept",
            Class::Moved => "moved",
            Class::Gained => "gained",
            Class::Lost => "lost",
            Class::Split => "split",
            Class::Merged => "merged",
            Class::Regrouped => "regrouped",
            Class::BlankChanged => "blank_changed",
        }
    }
}

/// One group: its class, its rows in A and in B (positions, ascending), and for a group with rows on both sides the m/z (ppm) and RT (min) shift of the
/// summed B rows' area-weighted centre against A's, and the change of the summed area in percent of A (`None` for zero A or incomplete measurements).
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub class: Class,
    pub a: Vec<usize>,
    pub b: Vec<usize>,
    pub d_mz_ppm: Option<f64>,
    pub d_rt: Option<f64>,
    pub area_pct: Option<f64>,
}

fn tol(p: &Params, mz: f64, k: f64) -> f64 {
    (p.ppm * mz * 1e-6).max(p.da) * k
}

/// The links of row `i` of `a` to the rows of `b` (sorted by m/z in `order`) at `k` times the tolerances, restricted to `keep` when given.
fn links<'a>(
    a: &'a Aligned,
    i: usize,
    b: &'a Aligned,
    order: &'a [usize],
    p: &'a Params,
    k: f64,
) -> impl Iterator<Item = usize> + 'a {
    let t = tol(p, a.mz[i], k);
    let lo = order.partition_point(move |&j| b.mz[j] < a.mz[i] - t);
    let q3 = |t: &Aligned, r: usize| t.q3.get(r).copied();
    order[lo..]
        .iter()
        .take_while(move |&&j| b.mz[j] <= a.mz[i] + t)
        .copied()
        .filter(move |&j| (b.rt[j] - a.rt[i]).abs() <= p.rt_tol * k)
        .filter(move |&j| match (q3(a, i), q3(b, j)) {
            (Some(x), Some(y)) => (x - y).abs() <= tol(p, x, k),
            (None, None) => true,
            _ => false,
        })
}

fn find(up: &mut [usize], mut x: usize) -> usize {
    while up[x] != x {
        up[x] = up[up[x]];
        x = up[x];
    }
    x
}

/// Area-weighted m/z and RT of `rows` of `t`, with their summed area (plain mean when the areas sum to 0).
fn centre(t: &Aligned, rows: &[usize]) -> (f64, f64, Option<f64>) {
    let weights: Option<Vec<f64>> = rows
        .iter()
        .map(|&r| row_area(t, r).map(|x| x.max(0.0)))
        .collect();
    let sum = weights
        .as_ref()
        .map(|w| w.iter().sum::<f64>())
        .filter(|v| v.is_finite());
    let (ws, div) = match (weights, sum) {
        (Some(w), Some(n)) if n > 0.0 => (w, n),
        _ => (vec![1.0; rows.len()], rows.len() as f64),
    };
    let mz = rows.iter().zip(&ws).map(|(&r, x)| t.mz[r] * x).sum::<f64>() / div;
    let rt = rows.iter().zip(&ws).map(|(&r, x)| t.rt[r] * x).sum::<f64>() / div;
    // Keep measured weights for the centre. A total needs full coverage: absence is zero, NA is unknown.
    let total = sum.filter(|_| {
        rows.iter()
            .all(|&r| !t.state[r * t.n_files..(r + 1) * t.n_files].contains(&CELL_NA))
    });
    (mz, rt, total)
}

fn group(a: &Aligned, b: &Aligned, class: Class, ra: Vec<usize>, rb: Vec<usize>) -> Group {
    let both = !ra.is_empty() && !rb.is_empty();
    let (ma, ta, sa) = centre(a, &ra);
    let (mb, tb, sb) = centre(b, &rb);
    Group {
        class,
        d_mz_ppm: both.then(|| (mb - ma) / ma * 1e6),
        d_rt: both.then_some(tb - ta),
        area_pct: sa
            .zip(sb)
            .filter(|(a, _)| both && *a > 0.0)
            .map(|(a, b)| 100.0 * (b - a) / a)
            .filter(|v| v.is_finite()),
        a: ra,
        b: rb,
    }
}

/// The rows of A left alone (`linked` false) whose only partner among the rows of B left alone, at `move_factor` times the tolerances, has no other
/// partner there: the row of B each one moved to.
fn second_chance(
    a: &Aligned,
    b: &Aligned,
    order: &[usize],
    linked: &[bool],
    p: &Params,
) -> Vec<Option<usize>> {
    let (na, nb) = (a.len(), b.len());
    let alone_b: Vec<usize> = order.iter().copied().filter(|&j| !linked[na + j]).collect();
    // Keep only the possible one-to-one partner. Even ambiguous A rows
    // must contribute to every B degree to prevent false unique matches.
    let mut sole = vec![None; na];
    let mut seen_b = vec![0usize; nb];
    for i in (0..na).filter(|&i| !linked[i] && super::usable(a, i)) {
        for (n, j) in links(a, i, b, &alone_b, p, p.move_factor).enumerate() {
            seen_b[j] += 1;
            sole[i] = (n == 0).then_some(j);
        }
    }
    for partner in &mut sole {
        *partner = partner.filter(|&j| seen_b[j] == 1);
    }
    sole
}

type BlankLevels<'a> = Option<&'a [Option<bool>]>;

/// The groups of `a` against `b`, ordered by the first row of A (then of B for the rows gained). `blanks`: per row, at the blank level in A and in B.
pub fn groups(
    a: &Aligned,
    b: &Aligned,
    p: &Params,
    blanks: (BlankLevels<'_>, BlankLevels<'_>),
) -> Vec<Group> {
    let (na, nb) = (a.len(), b.len());
    let mut order: Vec<usize> = (0..nb).filter(|&r| super::usable(b, r)).collect();
    order.sortc_by(|&x, &y| b.mz[x].total_cmp(&b.mz[y]).then(x.cmp(&y)));
    let mut up: Vec<usize> = (0..na + nb).collect();
    let mut linked = vec![false; na + nb];
    for i in (0..na).filter(|&r| super::usable(a, r)) {
        for j in links(a, i, b, &order, p, 1.0) {
            let (x, y) = (find(&mut up, i), find(&mut up, na + j));
            up[x.max(y)] = x.min(y);
            linked[i] = true;
            linked[na + j] = true;
        }
    }
    let moved_of_a = second_chance(a, b, &order, &linked, p);
    let mut members: Vec<(Vec<usize>, Vec<usize>)> = vec![(Vec::new(), Vec::new()); na + nb];
    for i in (0..na).filter(|&r| super::usable(a, r)) {
        let r = find(&mut up, i);
        members[r].0.push(i);
    }
    for j in (0..nb).filter(|&r| super::usable(b, r)) {
        let r = find(&mut up, na + j);
        members[r].1.push(j);
    }
    let mut moved_b = vec![false; nb];
    let mut out = Vec::new();
    for (ra, rb) in members
        .into_iter()
        .filter(|(x, y)| !x.is_empty() || !y.is_empty())
    {
        let class = match (ra.len(), rb.len()) {
            (1, 0) => match moved_of_a[ra[0]] {
                Some(j) => {
                    moved_b[j] = true;
                    out.push(group(a, b, Class::Moved, ra, vec![j]));
                    continue;
                }
                None => Class::Lost,
            },
            (0, _) => Class::Gained,
            (1, 1) => match blanks {
                (Some(x), Some(y))
                    if x[ra[0]].zip(y[rb[0]]).is_some_and(|(u, v)| u != v)
                        && row_area(a, ra[0]).is_some()
                        && row_area(b, rb[0]).is_some() =>
                {
                    Class::BlankChanged
                }
                _ => Class::Kept,
            },
            (1, _) => Class::Split,
            (_, 1) => Class::Merged,
            _ => Class::Regrouped,
        };
        out.push(group(a, b, class, ra, rb));
    }
    out.retain(|g| !(g.class == Class::Gained && moved_b[g.b[0]]));
    let key = |g: &Group| g.a.first().map_or_else(|| (1, g.b[0]), |&i| (0, i));
    out.sortc_by_key(key);
    out
}

#[test]
fn an_ion_is_not_an_mrm_transition_even_with_the_same_q1() {
    let ion = Aligned {
        mz: vec![200.0],
        rt: vec![5.0],
        ..Aligned::default()
    };
    let transition = Aligned {
        q3: vec![100.0],
        ..ion.clone()
    };
    let params = Params {
        allow_other_files: true,
        ..super::DEFAULT
    };
    for (a, b) in [(&ion, &transition), (&transition, &ion)] {
        assert_eq!(links(a, 0, b, &[0], &params, 1.0).count(), 0);
        assert_eq!(links(a, 0, a, &[0], &params, 1.0).count(), 1);
    }
}
