//! Orientation of one laid-out piece, the last step before it is placed: the principal axis of the atoms goes horizontal, the turn is then
//! nudged (at most 15 degrees) to the one that puts the most bonds on multiples of 30 degrees (horizontal and vertical count double), and the
//! piece is mirrored so that rings sit above their substituents and to the left of them (acyclic: the heavier end to the right).
//! Only +, -, *, / and sqrt (see `trig`), so the bytes are the same in the `.wasm`; mirrors never change the stereo, which comes from the record.
//! Kept small on purpose: the molkit `.wasm` has a size cap (no maps, no closures, no per-candidate allocation).

use super::trig::{angle, rot, sincos, PI, V};
use super::G;

const DEG: f64 = PI / 180.0;

#[inline(never)]
/// Distance of `a` degrees from the nearest multiple of `m`.
fn off(a: f64, m: f64) -> f64 {
    let r = a - (a / m).floor() * m;
    r.min(m - r)
}

/// 2 for a horizontal or vertical bond at `a` degrees, 1 for another multiple of 30 degrees (within half a degree), else 0.
#[inline(never)]
fn weight(a: f64) -> f64 {
    if off(a, 90.0) < 0.5 {
        2.0
    } else if off(a, 30.0) < 0.5 {
        1.0
    } else {
        0.0
    }
}

/// Turns every point by `deg` degrees.
#[inline(never)]
fn turn(p: &mut [V], deg: f64) {
    let sc = sincos(deg * DEG);
    p.iter_mut().for_each(|q| *q = rot(*q, sc));
}

/// Mean of coordinate `k` over the ring atoms (`r`) or the others, and whether there is any.
fn mean(g: &G, frag: &[usize], p: &[V], r: bool, k: usize) -> Option<f64> {
    let (mut s, mut n) = (0.0, 0.0);
    for (q, &a) in p.iter().zip(frag) {
        if g.rings_of[a].is_empty() != r {
            s += q[k];
            n += 1.0;
        }
    }
    (n > 0.0).then(|| s / n)
}

/// Turns and mirrors the piece `frag` (sorted atoms, all placed) of the layout in place.
pub(super) fn orient(g: &mut G, frag: &[usize]) {
    let nf = frag.len() as f64;
    let mut p: Vec<V> = frag.iter().map(|&a| g.pos[a].unwrap_or([0.0; 2])).collect();
    let c = [
        p.iter().map(|q| q[0]).sum::<f64>() / nf,
        p.iter().map(|q| q[1]).sum::<f64>() / nf,
    ];
    let (mut sxx, mut syy, mut sxy) = (0.0f64, 0.0f64, 0.0f64);
    for q in &p {
        let (x, y) = (q[0] - c[0], q[1] - c[1]);
        sxx += x * x;
        syy += y * y;
        sxy += x * y;
    }
    // a round piece (axes within 20 %) keeps the turn of the layout as its starting point
    let half = ((sxx - syy) * (sxx - syy) / 4.0 + sxy * sxy).sqrt();
    let (l1, l2) = ((sxx + syy) / 2.0 + half, (sxx + syy) / 2.0 - half);
    let base = if l2 <= 0.0 || l1 >= 1.2 * l2 {
        -0.5 * angle([sxx - syy, 2.0 * sxy]) / DEG
    } else {
        0.0
    };
    turn(&mut p, base);
    // every bond snapped to its nearest multiple of 30 degrees is a candidate (and no change); best score first, then the smallest change
    let mut ang = Vec::new();
    for &(a, b) in &g.bonds {
        if let (Ok(i), Ok(j)) = (frag.binary_search(&a), frag.binary_search(&b)) {
            ang.push(angle([p[j][0] - p[i][0], p[j][1] - p[i][1]]) / DEG);
        }
    }
    let score = |d: f64| ang.iter().map(|&a| weight(a + d)).sum::<f64>();
    let mut best = (score(0.0), 0.0f64);
    for &a in &ang {
        let d = -(a - (a / 30.0).round() * 30.0);
        let s = score(d);
        if s > best.0 || (s == best.0 && d.abs() < best.1.abs() - 1e-9) {
            best = (s, d);
        }
    }
    turn(&mut p, best.1);
    // rings above their substituents (mirror across the horizontal axis)
    if let (Some(r), Some(s)) = (mean(g, frag, &p, true, 1), mean(g, frag, &p, false, 1))
        && r < s - 1e-6
    {
        p.iter_mut().for_each(|q| q[1] = -q[1]);
    }
    // then rings left of the centre of the piece; an acyclic piece has its heavier end right
    let mx = p.iter().map(|q| q[0]).sum::<f64>() / nf;
    let right = match mean(g, frag, &p, true, 0) {
        Some(r) => mx - r,
        None => p
            .iter()
            .zip(frag)
            .map(|(q, &a)| (q[0] - mx) * g.mass[a])
            .sum::<f64>(),
    };
    if right < -1e-6 {
        p.iter_mut().for_each(|q| q[0] = -q[0]);
    }
    for (&a, q) in frag.iter().zip(p) {
        g.pos[a] = Some(q);
    }
}
