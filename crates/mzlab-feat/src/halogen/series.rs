//! Homologous series: rows that differ by one CH2 or CF2 (the exact unit mass within ppm) with the retention time rising from one member to the next.
//! Each row takes its best successor (smallest error) and each row has one predecessor; a link is kept when the two choices agree, so an
//! isomer pair never merges two chains. A chain with `min_members` rows is a candidate series with its steps, never an identification.

use super::{Params, Units};
use crate::aligned::Aligned;
use mzlab_core::kendrick::unit_by_id;

/// Series listed at most per run is not capped: they are the result. Chains shorter than `min_members` are counted.
#[derive(Debug, Clone)]
pub struct Series {
    pub unit: &'static str,
    pub members: Vec<usize>,
    /// ppm error of the step from the previous member (0 for the first) and RT step from it.
    pub ppm: Vec<f64>,
    pub rt_step: Vec<f64>,
}

impl Series {
    pub fn rt_median(&self) -> f64 {
        let mut v: Vec<f64> = self.rt_step.iter().skip(1).copied().collect();
        crate::sortc::by(&mut v, |a, b| a.total_cmp(b));
        let m = v.len() / 2;
        if v.len() % 2 == 1 {
            v[m]
        } else {
            (v[m - 1] + v[m]) / 2.0
        }
    }

    /// Standard deviation of the RT steps over their mean: how regular the series is in time.
    pub fn rt_cv(&self) -> f64 {
        let v: Vec<f64> = self.rt_step.iter().skip(1).copied().collect();
        let n = v.len() as f64;
        let mean = v.iter().sum::<f64>() / n;
        let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        var.sqrt() / mean
    }
}

fn units_of(u: Units) -> &'static [&'static str] {
    match u {
        Units::Both => &["CH2", "CF2"],
        Units::Ch2 => &["CH2"],
        Units::Cf2 => &["CF2"],
        Units::Off => &[],
    }
}

/// The series of every unit asked for, and the number of chains cut for having fewer than `min_members` rows.
pub fn find_series(t: &Aligned, p: &Params) -> (Vec<Series>, usize) {
    let mut out = Vec::new();
    let mut short = 0;
    for &id in units_of(p.series) {
        let (s, c) = chains(t, p, id);
        out.extend(s);
        short += c;
    }
    (out, short)
}

fn chains(t: &Aligned, p: &Params, id: &'static str) -> (Vec<Series>, usize) {
    let mass = unit_by_id(id).mass;
    let n = t.len();
    let order: Vec<usize> = crate::sortc::order(n, &mut |i, j| {
        crate::sortc::asc_nan_last(t.mz[i], t.mz[j]).then(i.cmp(&j))
    })
    .into_iter()
    .map(|i| i as usize)
    .collect();
    let sorted: Vec<f64> = order.iter().map(|&i| t.mz[i]).collect();
    // links[i] = candidates j for i as predecessor: (ppm error, rt step, j)
    let mut next: Vec<Option<(f64, f64, usize)>> = vec![None; n];
    let mut prev: Vec<Option<(f64, f64, usize)>> = vec![None; n];
    let better = |a: (f64, f64, usize), b: Option<(f64, f64, usize)>| match b {
        None => true,
        Some(b) => (a.0.abs(), a.1, a.2) < (b.0.abs(), b.1, b.2),
    };
    for &i in &order {
        let target = t.mz[i] + mass;
        let tol = target * p.ppm * 1e-6;
        let lo = sorted.partition_point(|&m| m < target - tol);
        for &j in &order[lo..] {
            if t.mz[j] > target + tol {
                break;
            }
            let dt = t.rt[j] - t.rt[i];
            if dt < p.rt_min_step || dt > p.rt_max_step {
                continue;
            }
            let c = ((t.mz[j] - target) / target * 1e6, dt);
            if better((c.0, c.1, j), next[i]) {
                next[i] = Some((c.0, c.1, j));
            }
            if better((c.0, c.1, i), prev[j]) {
                prev[j] = Some((c.0, c.1, i));
            }
        }
    }
    let kept = |i: usize| next[i].filter(|&(_, _, j)| prev[j].map(|x| x.2) == Some(i));
    let has_prev = |i: usize| prev[i].is_some_and(|(_, _, h)| kept(h).map(|x| x.2) == Some(i));
    let (mut out, mut short) = (Vec::new(), 0);
    for &i in &order {
        if has_prev(i) || kept(i).is_none() {
            continue;
        }
        let mut s = Series {
            unit: id,
            members: vec![i],
            ppm: vec![0.0],
            rt_step: vec![0.0],
        };
        let mut at = i;
        while let Some((ppm, dt, j)) = kept(at) {
            s.members.push(j);
            s.ppm.push(ppm);
            s.rt_step.push(dt);
            at = j;
        }
        if s.members.len() >= p.min_members {
            out.push(s);
        } else {
            short += 1;
        }
    }
    (out, short)
}
