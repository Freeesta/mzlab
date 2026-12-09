//! Orientation of one laid-out piece, the last step before it is placed: the principal axis of the atoms goes horizontal, the turn is then
//! nudged (at most 15 degrees) to the one that puts the most bonds on multiples of 30 degrees (horizontal and vertical count double), and the
//! piece is mirrored so that rings sit above their substituents and to the left of them (acyclic: the heavier end to the right).
//! Only +, -, *, / and sqrt (see `trig`), so the bytes are the same in the `.wasm`; mirrors never change the stereo, which comes from the record.

use super::trig::{angle, rot, sincos, PI, V};

const DEG: f64 = PI / 180.0;
/// Principal axes this close in length are not told apart: the turn of the layout is kept as the starting point.
const ROUND: f64 = 1.2;

/// The angle (degrees, 0 to 180) of the bond `v` seen after a turn.
fn deg(v: V) -> f64 {
    let a = angle(v) / DEG;
    if a < 0.0 {
        a + 180.0
    } else {
        a
    }
}

/// Distance of an angle in degrees from the nearest multiple of `m`.
fn off(a: f64, m: f64) -> f64 {
    let r = a - (a / m).floor() * m;
    r.min(m - r)
}

/// Points of the piece turned by the angle with sine and cosine `sc`.
fn turned(p: &[V], sc: (f64, f64)) -> Vec<V> {
    p.iter().map(|&q| rot(q, sc)).collect()
}

/// Score of a turn: 2 per horizontal or vertical bond, 1 per other bond on a multiple of 30 degrees (within half a degree).
fn score(p: &[V], bonds: &[(usize, usize)]) -> f64 {
    bonds
        .iter()
        .map(|&(a, b)| {
            let d = deg([p[b][0] - p[a][0], p[b][1] - p[a][1]]);
            if off(d, 90.0) < 0.5 {
                2.0
            } else if off(d, 30.0) < 0.5 {
                1.0
            } else {
                0.0
            }
        })
        .sum()
}

/// The points of a piece (`bonds` index into `p`; `ring[i]` tells an atom of a ring; `mass[i]` its weight) oriented as described above.
pub fn orient(p: &[V], bonds: &[(usize, usize)], ring: &[bool], mass: &[f64]) -> Vec<V> {
    let n = p.len();
    if n < 2 || bonds.is_empty() {
        return p.to_vec();
    }
    let nf = n as f64;
    let c = [
        p.iter().map(|q| q[0]).sum::<f64>() / nf,
        p.iter().map(|q| q[1]).sum::<f64>() / nf,
    ];
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for q in p {
        let (x, y) = (q[0] - c[0], q[1] - c[1]);
        sxx += x * x;
        syy += y * y;
        sxy += x * y;
    }
    let half = ((sxx - syy) * (sxx - syy) / 4.0 + sxy * sxy).sqrt();
    let (l1, l2) = ((sxx + syy) / 2.0 + half, (sxx + syy) / 2.0 - half);
    let base = if l2 <= 0.0 || l1 / l2 >= ROUND {
        -0.5 * angle([sxx - syy, 2.0 * sxy])
    } else {
        0.0
    };
    let start = turned(p, sincos(base));
    // candidates: every bond snapped to its nearest multiple of 30 degrees, plus no change; the best score wins, then the smallest change
    let mut best = (score(&start, bonds), 0.0f64);
    for &(a, b) in bonds {
        let d = angle([start[b][0] - start[a][0], start[b][1] - start[a][1]]) / DEG;
        let delta = -(d - (d / 30.0).round() * 30.0);
        let s = score(&turned(&start, sincos(delta * DEG)), bonds);
        if s > best.0 || (s == best.0 && delta.abs() < best.1.abs() - 1e-9) {
            best = (s, delta);
        }
    }
    let mut q = turned(&start, sincos(best.1 * DEG));
    // mirror across the horizontal axis: rings above their substituents; then across the vertical one: rings left (acyclic: heavy end right)
    let mean = |q: &[V], k: usize, f: &dyn Fn(usize) -> bool| {
        let w: Vec<f64> = (0..n).filter(|&i| f(i)).map(|i| q[i][k]).collect();
        (!w.is_empty()).then(|| w.iter().sum::<f64>() / w.len() as f64)
    };
    if let (Some(r), Some(s)) = (mean(&q, 1, &|i| ring[i]), mean(&q, 1, &|i| !ring[i])) {
        if r < s - 1e-6 {
            q.iter_mut().for_each(|v| v[1] = -v[1]);
        }
    }
    let mx = q.iter().map(|v| v[0]).sum::<f64>() / nf;
    let left = if ring.iter().any(|&r| r) {
        mean(&q, 0, &|i| ring[i]).map(|r| mx - r)
    } else {
        let m: f64 = mass.iter().sum();
        Some(
            q.iter()
                .zip(mass)
                .map(|(v, w)| (v[0] - mx) * w)
                .sum::<f64>()
                / m.max(1e-9),
        )
    };
    if let Some(l) = left {
        // l > 0 is the right side: rings left of the centre of the piece, or the heavy end of a chain right of it
        if l < -1e-6 {
            q.iter_mut().for_each(|v| v[0] = -v[0]);
        }
    }
    q
}
