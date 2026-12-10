//! Which neutral losses of an MS2 peak from its precursor are plausible: a composition of up to C6 N3 O4 S P Cl F3 Br with RDBE >= -0.5, or the sum
//! of two such losses (H2O + NH3, 2 HF). Evidence for the chimera check of `purity`, never a verdict.

use super::explain::atom_mass;
use crate::sortc::SortC;
use std::sync::OnceLock;

const LOSS_ELEMENTS: [(&str, i64); 8] = [
    ("C", 7),
    ("N", 4),
    ("O", 5),
    ("S", 2),
    ("P", 2),
    ("Cl", 2),
    ("F", 4),
    ("Br", 2),
];

fn loss_table() -> Vec<f64> {
    // (mass, [C, N, O, S, P, Cl, F, Br] counts)
    let mut heavy: Vec<(f64, [i64; 8])> = vec![(0.0, [0; 8])];
    for (e, (el, n_max)) in LOSS_ELEMENTS.iter().enumerate() {
        let am = atom_mass(el).unwrap_or(0.0);
        let mut new = Vec::with_capacity(heavy.len() * *n_max as usize);
        for (m, d) in &heavy {
            for n in 0..*n_max {
                let mut d2 = *d;
                d2[e] = n;
                new.push((m + n as f64 * am, d2));
            }
        }
        heavy = new;
    }
    let h_mass = atom_mass("H").unwrap_or(0.0);
    let mut out = Vec::new();
    for (m, d) in &heavy {
        let (c, n, x) = (d[0], d[1] + d[4], d[5] + d[6] + d[7]);
        let empty = d.iter().all(|&v| v == 0);
        for h in 0..=(2 * c + n + 3 - x) {
            let rdbe = c as f64 - (h + x) as f64 / 2.0 + n as f64 / 2.0 + 1.0;
            if rdbe < -0.5 || (empty && h < 1) {
                continue;
            }
            out.push(m + h as f64 * h_mass);
        }
    }
    out.sortc_by(|a, b| a.partial_cmp(b).unwrap());
    out.retain(|&m| m <= 60.5); // only losses up to 60 Da are tested, a pair adds two of them
    out.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    out
}

/// True when a neutral loss (Da) has an elemental composition of up to C6 N3 O4 S P Cl F3 Br with RDBE >= -0.5 (radicals included) within `tol_da`.
/// The sum of two such losses counts too. Only small losses (<= 60 Da) are tested; larger ones count as plausible.
pub fn plausible_loss(loss: f64, tol_da: f64) -> bool {
    static LOSSES: OnceLock<Vec<f64>> = OnceLock::new();
    if loss > 60.0 {
        return true;
    }
    if loss < 0.9 {
        return false;
    }
    let t = LOSSES.get_or_init(loss_table);
    let near = |x: f64| {
        let j = t.partition_point(|&v| v < x);
        [j as i64 - 1, j as i64]
            .iter()
            .any(|&k| k >= 0 && (k as usize) < t.len() && (t[k as usize] - x).abs() <= tol_da)
    };
    // a single closed-shell or radical loss, or the sum of two with a heavy atom each (H2O + NH3, 2 HF, 2 NH3: RDBE -1 as a whole, two plausible neutrals)
    near(loss)
        || t.iter()
            .take_while(|&&a| a <= loss / 2.0 + tol_da)
            .any(|&a| a >= 10.0 && near(loss - a)) // no pair of hydrogen-only entries: H4 stays implausible
}

#[cfg(test)]
mod loss_pair_tests {
    use super::plausible_loss;

    #[test]
    fn the_sum_of_two_plausible_neutrals_is_plausible() {
        // H2O + NH3, 2 HF, 2 NH3
        for l in [35.0371, 40.0124, 34.0525] {
            assert!(plausible_loss(l, 0.01), "{l}");
        }
        // four hydrogens are no loss
        assert!(!plausible_loss(4.0313, 0.01));
    }
}
