//! The collision-energy envelope of a compound grouped from several library spectra (LIB-CE-ENVELOPE): per fragment the lowest and the highest
//! relative intensity over the energies, so the tab shows whether a match holds across energies or rests on one spectrum. Computed from the spectra
//! of the group only; it changes no score and no order.

use crate::matchres::{Compound, SpectrumMatch};
use mzlab_picchi::sortc::SortC;

/// The envelope: fragments by m/z with their lowest and highest intensity (maximum 1; a spectrum without the fragment counts as 0), and the energies used.
#[derive(Debug, Clone, PartialEq)]
pub struct Envelope {
    pub mz: Vec<f64>,
    pub min: Vec<f64>,
    pub max: Vec<f64>,
    pub ces: Vec<String>,
}

/// The envelope of the spectra of `c` that share the adduct of the best one; `None` unless they were measured at two or more different energies.
/// `tol` is the width (Da) inside which peaks of different spectra are the same fragment.
pub fn envelope(c: &Compound, tol: f64) -> Option<Envelope> {
    let first = c.spectra.first()?;
    let group: Vec<&SpectrumMatch> = c
        .spectra
        .iter()
        .filter(|s| s.adduct == first.adduct && !s.ce.trim().is_empty())
        .collect();
    let mut ces: Vec<String> = Vec::new();
    for s in &group {
        if !ces.contains(&s.ce) {
            ces.push(s.ce.clone());
        }
    }
    if ces.len() < 2 {
        return None;
    }
    let mut peaks: Vec<(f64, f64, usize)> = Vec::new();
    for (k, s) in group.iter().enumerate() {
        for (m, i) in s.library_mz.iter().zip(&s.library_it) {
            peaks.push((*m, *i, k));
        }
    }
    peaks.sortc_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Envelope {
        mz: Vec::new(),
        min: Vec::new(),
        max: Vec::new(),
        ces,
    };
    let mut at = 0;
    while at < peaks.len() {
        let start = peaks[at].0;
        let mut end = at;
        while end < peaks.len() && peaks[end].0 - start <= tol {
            end += 1;
        }
        let mut best = vec![0.0f64; group.len()];
        let mut sum = 0.0;
        for p in &peaks[at..end] {
            best[p.2] = best[p.2].max(p.1);
            sum += p.0;
        }
        let hi = best.iter().cloned().fold(0.0, f64::max);
        if hi >= 0.02 {
            out.mz.push(sum / (end - at) as f64);
            out.min
                .push(best.iter().cloned().fold(f64::INFINITY, f64::min));
            out.max.push(hi);
        }
        at = end;
    }
    Some(out)
}

/// Writes the `envelope` member of a compound into the JSON text `o` (nothing when the compound has none).
pub fn envelope_json(o: &mut String, c: &Compound, hr: bool) {
    let Some(e) = envelope(c, if hr { 0.01 } else { 0.5 }) else {
        return;
    };
    super::field(o, "envelope");
    o.push('{');
    super::floats(o, "mz", &e.mz);
    super::floats(o, "min", &e.min);
    super::floats(o, "max", &e.max);
    super::field(o, "ces");
    o.push_str(&serde_json::to_string(&e.ces).unwrap_or_else(|_| "[]".into()));
    o.push('}');
}
