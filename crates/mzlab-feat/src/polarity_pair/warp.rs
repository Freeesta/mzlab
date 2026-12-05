//! The RT map of the negative method onto the positive one (`rt_warp = piecewise`), for two gradients or dead times. Anchors are the ions both tables
//! hold: a negative row and its nearest positive row in RT among those of the same neutral mass (within `mass_tol`, any adduct pair) and within
//! `rt_gap`, kept only when the choice is mutual. The map through them is the one of `features.union` (`series_union::fit`); every anchor is logged.

use super::pairs::within;
use super::params::Params;
use super::table::Row;
use mzlab_core::series_union::{fit, Curve};

/// One anchor: a positive row and a negative row of the same neutral mass, nearest of each other in RT.
pub struct Anchor {
    pub pos: usize,
    pub neg: usize,
}

pub struct Map {
    pub anchors: Vec<Anchor>,
    /// None with fewer than 3 anchors: the RTs are compared as they are.
    pub curve: Option<Curve>,
    /// The RT of every negative row on the positive axis.
    pub rt: Vec<f64>,
}

/// The nearest partner in RT of every row of one side (`side` gives (row, partner) of a candidate), the lowest index on a tie.
fn nearest(
    c: &[(usize, usize, f64)],
    n: usize,
    side: impl Fn(&(usize, usize, f64)) -> (usize, usize),
) -> Vec<Option<usize>> {
    let mut best: Vec<Option<(f64, usize)>> = vec![None; n];
    for x in c {
        let (row, other) = side(x);
        let gap = x.2.abs();
        if best[row].is_none_or(|(g, o)| gap < g || (gap == g && other < o)) {
            best[row] = Some((gap, other));
        }
    }
    best.into_iter().map(|b| b.map(|b| b.1)).collect()
}

pub fn build(pos: &[Row], neg: &[Row], p: &Params) -> Map {
    let raw: Vec<f64> = neg.iter().map(|r| r.rt).collect();
    let c: Vec<(usize, usize, f64)> = within(pos, neg, &raw, p, p.rt_gap)
        .iter()
        .map(|x| (x.pos, x.neg, x.drt))
        .collect();
    let of_pos = nearest(&c, pos.len(), |x| (x.0, x.1));
    let of_neg = nearest(&c, neg.len(), |x| (x.1, x.0));
    let anchors: Vec<Anchor> = (0..neg.len())
        .filter_map(|j| {
            of_neg[j]
                .filter(|&i| of_pos[i] == Some(j))
                .map(|i| Anchor { pos: i, neg: j })
        })
        .collect();
    let curve = fit(anchors
        .iter()
        .map(|a| (neg[a.neg].rt, pos[a.pos].rt - neg[a.neg].rt))
        .collect());
    let rt = raw
        .iter()
        .map(|&t| t + curve.as_ref().map_or(0.0, |c| c.shift(t)))
        .collect();
    Map { anchors, curve, rt }
}
