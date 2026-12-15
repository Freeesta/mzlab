//! Variable attachment points in the V3000 writer: the open end is a `*` atom at the centre of the end points, and the bond of the
//! substituent to its first end point is written as `ENDPTS=(k a1 .. ak) ATTACH=ANY` (the form `read_v3000` takes back).

use crate::model::{Mol, Variable};

impl Mol {
    /// Position of the `*` atom of each variable attachment (in `order`): the mean of its end points (zeros without coordinates).
    pub(crate) fn star_positions(&self, xyz: &[[f64; 3]], order: &[usize]) -> Vec<[f64; 3]> {
        order
            .iter()
            .map(|&k| {
                let v = &self.variable[k];
                let mut c = [0.0; 3];
                for &e in &v.ends {
                    for (s, x) in c.iter_mut().zip(xyz[e as usize]) {
                        *s += x / v.ends.len() as f64;
                    }
                }
                c
            })
            .collect()
    }

    /// The variable attachment whose real bond joins `a` and `b`, as (index, record).
    pub(crate) fn variable_of_bond(&self, a: usize, b: usize) -> Option<(usize, &Variable)> {
        self.variable.iter().enumerate().find(|(_, v)| {
            let (s, e) = (v.sub as usize, v.ends[0] as usize);
            (s, e) == (a, b) || (e, s) == (a, b)
        })
    }
}

/// The bond line (after its index) of the star atom `star` (1-based) to the substituent of `v`.
pub(crate) fn endpts_line(order: u8, star: usize, v: &Variable) -> String {
    let ends: String = v.ends.iter().map(|e| format!(" {}", e + 1)).collect();
    format!(
        "{order} {star} {} ENDPTS=({}{ends}) ATTACH=ANY",
        v.sub + 1,
        v.ends.len()
    )
}
