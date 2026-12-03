//! PFAS evidence arithmetic: mass defect per carbon against mass per carbon (MD/C, m/C), the choice of the candidate formula and the search of diagnostic fragment
//! ions, neutral losses and CF2 ladders in one MS2 spectrum. Masses come from `mzlab_core::elements`; the fragment and loss lists are data below.
//! Everything is EVIDENCE for a CANDIDATE (counts and ppm errors): nothing here says what an ion is. Used by `flow_pfas` (CLI, app and `.wasm`).

use mzlab_core::elements::{mass_of, ELECTRON};

/// A fragment ion often seen in the MS2 of perfluoroalkyl substances; `pol` is the polarity of the ion (+1 or -1).
pub struct Fragment {
    pub id: &'static str,
    pub label: &'static str,
    pub parts: &'static [(&'static str, u32)],
    pub pol: i8,
}

/// A neutral loss (the difference between the precursor and a product ion) often seen for PFAS.
pub struct Loss {
    pub id: &'static str,
    pub label: &'static str,
    pub parts: &'static [(&'static str, u32)],
}

const fn frag(id: &'static str, parts: &'static [(&'static str, u32)], pol: i8) -> Fragment {
    Fragment {
        id,
        label: id,
        parts,
        pol,
    }
}

pub const FRAGMENTS: [Fragment; 10] = [
    frag("CF3", &[("C", 1), ("F", 3)], -1),
    frag("C2F5", &[("C", 2), ("F", 5)], -1),
    frag("C3F7", &[("C", 3), ("F", 7)], -1),
    frag("C4F9", &[("C", 4), ("F", 9)], -1),
    frag("FSO3", &[("F", 1), ("S", 1), ("O", 3)], -1),
    frag("SO3", &[("S", 1), ("O", 3)], -1),
    frag("CF3", &[("C", 1), ("F", 3)], 1),
    frag("C2F5", &[("C", 2), ("F", 5)], 1),
    frag("C3F7", &[("C", 3), ("F", 7)], 1),
    frag("C4F9", &[("C", 4), ("F", 9)], 1),
];

pub const LOSSES: [Loss; 8] = [
    Loss {
        id: "HF",
        label: "HF",
        parts: &[("H", 1), ("F", 1)],
    },
    Loss {
        id: "2HF",
        label: "2 HF",
        parts: &[("H", 2), ("F", 2)],
    },
    Loss {
        id: "CO2",
        label: "CO2",
        parts: &[("C", 1), ("O", 2)],
    },
    Loss {
        id: "HFCO2",
        label: "HF + CO2",
        parts: &[("H", 1), ("F", 1), ("C", 1), ("O", 2)],
    },
    Loss {
        id: "CF2",
        label: "CF2",
        parts: &[("C", 1), ("F", 2)],
    },
    Loss {
        id: "C2F4",
        label: "C2F4",
        parts: &[("C", 2), ("F", 4)],
    },
    Loss {
        id: "C3F6",
        label: "C3F6",
        parts: &[("C", 3), ("F", 6)],
    },
    Loss {
        id: "SO3",
        label: "SO3",
        parts: &[("S", 1), ("O", 3)],
    },
];

/// Monoisotopic mass of a list of (element, count).
pub fn mass(parts: &[(&str, u32)]) -> f64 {
    parts
        .iter()
        .map(|(e, n)| mass_of(e).unwrap_or(0.0) * f64::from(*n))
        .sum()
}

/// The mass of the CF2 step between the members of a perfluoroalkyl ladder.
pub fn cf2() -> f64 {
    mass(&[("C", 1), ("F", 2)])
}

/// m/z of a fragment ion: the electron is added to an anion and taken from a cation.
pub fn fragment_mz(f: &Fragment) -> f64 {
    mass(f.parts) - f64::from(f.pol) * ELECTRON
}

/// The number of atoms of `el` in a formula written like `C8F15O2` (0 when there is none); `Cl` is never read as `C`.
pub fn atoms(formula: &str, el: &str) -> u32 {
    let b = formula.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_uppercase() {
            i += 1;
            continue;
        }
        let s = i;
        i += 1;
        while i < b.len() && b[i].is_ascii_lowercase() {
            i += 1;
        }
        let sym = &formula[s..i];
        let d = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if sym == el {
            return if d == i {
                1
            } else {
                formula[d..i].parse().unwrap_or(0)
            };
        }
    }
    0
}

/// The candidate formula of an ion among the results of the composition search: the smallest |ppm| among those with at least `min_f` fluorines and one carbon
/// (the first on a tie). `results` are (formula, ppm); the answer has the number of candidates that passed.
pub fn pick_formula(results: &[(String, f64)], min_f: u32) -> Option<(String, f64, usize)> {
    let ok: Vec<&(String, f64)> = results
        .iter()
        .filter(|r| atoms(&r.0, "F") >= min_f && atoms(&r.0, "C") > 0)
        .collect();
    let best = ok.iter().fold(None::<&&(String, f64)>, |b, r| match b {
        Some(x) if x.1.abs() <= r.1.abs() => b,
        _ => Some(r),
    })?;
    Some((best.0.clone(), best.1, ok.len()))
}

/// Mass per carbon, mass defect (m/z minus its nearest integer) and mass defect per carbon of an ion with `c` carbons; None without carbons.
pub fn mdc(mz: f64, c: u32) -> Option<(f64, f64, f64)> {
    if c == 0 || mz.is_nan() || mz <= 0.0 {
        return None;
    }
    let md = mz - mz.round();
    Some((mz / f64::from(c), md / f64::from(c), md))
}

/// One matched fragment or loss: the expected m/z (a loss: the mass), the peak found, its error in ppm and its height in % of the base peak.
pub struct Hit {
    pub id: &'static str,
    pub label: &'static str,
    pub expected: f64,
    pub observed: f64,
    pub ppm: f64,
    pub rel: f64,
}

/// The evidence of one MS2 spectrum.
pub struct Evidence {
    pub frags: Vec<Hit>,
    pub losses: Vec<Hit>,
    pub cf2: usize,
    pub peaks: usize,
}

impl Evidence {
    /// Fragments + losses + 1 when there is a CF2 ladder.
    pub fn n(&self) -> usize {
        self.frags.len() + self.losses.len() + usize::from(self.cf2 > 0)
    }
}

/// Diagnostic fragments and neutral losses of one MS2 spectrum (centroids `mz`, `y`) of the precursor `prec` with polarity `pol`. `tol_ppm` is the tolerance on a
/// product ion, `min_rel` the smallest peak in % of the base peak; the closest peak inside the tolerance counts (the first on a tie).
pub fn search(mz: &[f64], y: &[f64], prec: f64, pol: i8, tol_ppm: f64, min_rel: f64) -> Evidence {
    let top = y.iter().fold(0.0_f64, |a, v| a.max(*v));
    let pk: Vec<(f64, f64)> = mz
        .iter()
        .zip(y)
        .map(|(m, v)| (*m, if top > 0.0 { 100.0 * v / top } else { 0.0 }))
        .filter(|p| p.1 >= min_rel)
        .collect();
    let near = |target: f64| {
        let mut best: Option<(f64, f64)> = None;
        for &p in &pk {
            let d = p.0 - target;
            if d.abs() <= tol_ppm * 1e-6 * target
                && best.is_none_or(|b| d.abs() < (b.0 - target).abs())
            {
                best = Some(p);
            }
        }
        best
    };
    let mut ev = Evidence {
        frags: vec![],
        losses: vec![],
        cf2: 0,
        peaks: pk.len(),
    };
    for f in FRAGMENTS.iter().filter(|f| f.pol == pol) {
        let m = fragment_mz(f);
        if let Some(p) = near(m) {
            ev.frags.push(Hit {
                id: f.id,
                label: f.label,
                expected: m,
                observed: p.0,
                ppm: (p.0 - m) / m * 1e6,
                rel: p.1,
            });
        }
    }
    for l in &LOSSES {
        let dm = mass(l.parts);
        let t = prec - dm;
        if let Some(p) = near(t).filter(|_| dm > 1.0) {
            ev.losses.push(Hit {
                id: l.id,
                label: l.label,
                expected: dm,
                observed: p.0,
                ppm: (p.0 - t) / t * 1e6,
                rel: p.1,
            });
        }
    }
    // pairs of peaks that differ by CF2: a ladder of perfluoroalkyl fragments
    let step = cf2();
    for i in 0..pk.len() {
        for j in i + 1..pk.len() {
            if (pk[j].0 - pk[i].0 - step).abs() <= tol_ppm * 1e-6 * pk[j].0 {
                ev.cf2 += 1;
            }
        }
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_are_read_by_symbol() {
        assert_eq!(
            (
                atoms("C8F15O2", "C"),
                atoms("C8F15O2", "F"),
                atoms("F3Cl2", "C")
            ),
            (8, 15, 0)
        );
        assert_eq!(atoms("CF3", "C"), 1);
        let r = vec![
            ("C24HN2O4S".to_string(), -0.1),
            ("C8F15O2".to_string(), 0.3),
            ("C10HF8N2O7".to_string(), -0.6),
        ];
        assert_eq!(pick_formula(&r, 3), Some(("C8F15O2".to_string(), 0.3, 2)));
        assert_eq!(pick_formula(&r[..1], 3), None);
    }

    #[test]
    fn mass_defect_per_carbon() {
        let (mc, d, md) = mdc(412.9664, 8).unwrap();
        assert!(
            (mc - 51.6208).abs() < 1e-3
                && (d - md / 8.0).abs() < 1e-12
                && (md + 0.0336).abs() < 1e-6
        );
        assert!(mdc(412.9664, 0).is_none());
    }

    fn anion(n: u32) -> f64 {
        f64::from(n) * 12.0 + f64::from(2 * n + 1) * 18.99840316273 + ELECTRON
    }

    #[test]
    fn fragments_and_losses_are_counted_with_their_error() {
        let mz = [anion(1), anion(2), anion(3), anion(4), 368.97657, 250.1234];
        let y = [30.0, 40.0, 100.0, 60.0, 80.0, 90.0];
        let ev = search(&mz, &y, 412.9664, -1, 5.0, 1.0);
        let ids: Vec<&str> = ev.frags.iter().map(|h| h.id).collect();
        assert_eq!(ids, ["CF3", "C2F5", "C3F7", "C4F9"]);
        assert_eq!(ev.losses.iter().map(|h| h.id).collect::<Vec<_>>(), ["CO2"]);
        assert!(ev.frags.iter().all(|h| h.ppm.abs() < 1e-3) && ev.losses[0].ppm.abs() < 2.0);
        assert_eq!((ev.cf2, ev.n()), (3, 6));
        // an unrelated spectrum has no evidence, and the polarity counts
        let other = search(
            &[101.0233, 155.5, 210.7, 288.1],
            &[100.0, 40.0, 30.0, 20.0],
            412.9664,
            -1,
            5.0,
            1.0,
        );
        assert_eq!(other.n(), 0);
        assert!(search(&mz, &y, 412.9664, 1, 5.0, 1.0).frags.is_empty());
        // a peak under min_rel is not searched
        assert!(search(
            &mz,
            &[0.5, 0.5, 0.5, 0.5, 100.0, 90.0],
            412.9664,
            -1,
            5.0,
            1.0
        )
        .frags
        .is_empty());
    }
}
