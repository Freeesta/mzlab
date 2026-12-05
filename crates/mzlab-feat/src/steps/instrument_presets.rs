//! Presets named after the instrument (mzflow study, decision "instrument presets"): unit resolution ±0.5 Da and Orbitrap ±5 ppm.
//! On `features.detect` they write the values of `lr` and `hr` (the detection has channels, not an m/z tolerance); on `features.align` and
//! `features.gapfill` they write the m/z tolerance. None is ever picked from the data (empty facets) and no step makes one its default.

use mzlab_core::step::{Facets, Preset};

use super::detect::num;

/// The ids, in the order of the descriptors.
pub const UNIT: &str = "unit";
pub const ORBITRAP: &str = "orbitrap";
const UNIT_TITLE: &str = "Unit-resolution instrument (triple quadrupole, ion trap), ±0.5 Da";
const ORBITRAP_TITLE: &str = "Orbitrap, ±5 ppm";
/// The owner's tolerances.
pub const UNIT_TOL_DA: f64 = 0.5;
pub const ORBITRAP_PPM: f64 = 5.0;

/// The two presets of `features.detect`, built on the values of `lr` and `hr` so they never drift from them.
pub(super) fn detect(lr: &Preset, hr: &Preset) -> Vec<Preset> {
    vec![
        Preset {
            id: UNIT,
            title: UNIT_TITLE,
            when: Facets::default(),
            params: lr.params.clone(),
            evidence: "the values of lr: channels of 1 Da (±0.5 Da); the ±0.5 Da m/z tolerance of the table is the unit preset of features.align and features.gapfill",
            algorithm: lr.algorithm,
        },
        Preset {
            id: ORBITRAP,
            title: ORBITRAP_TITLE,
            when: Facets::default(),
            params: hr.params.clone(),
            evidence: "the values of hr: channels of 4 ppm; the ±5 ppm m/z tolerance of the table is the orbitrap preset of features.align and features.gapfill",
            algorithm: hr.algorithm,
        },
    ]
}

/// The two presets of a step that matches m/z (`features.align`, `features.gapfill`): `tol_da` 0.5 or `ppm` 5 (the default of `ppm`, named).
pub(super) fn tolerance() -> Vec<Preset> {
    vec![
        Preset {
            id: UNIT,
            title: UNIT_TITLE,
            when: Facets::default(),
            params: vec![("tol_da", num(UNIT_TOL_DA))],
            evidence: "the owner's tolerance for unit resolution; left out, the recipe of the file (measured window or 0.35 Da); features.estimate may propose another",
            algorithm: None,
        },
        Preset {
            id: ORBITRAP,
            title: ORBITRAP_TITLE,
            when: Facets::default(),
            params: vec![("ppm", num(ORBITRAP_PPM))],
            evidence: "the owner's tolerance for an Orbitrap, equal to the default of ppm; features.estimate may propose another",
            algorithm: None,
        },
    ]
}

#[cfg(test)]
#[path = "instrument_presets_tests.rs"]
mod tests;
