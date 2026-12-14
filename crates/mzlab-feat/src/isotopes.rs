//! Isotopologues inside one file, before any alignment: 13C, 34S, 37Cl, 81Br, charge 1-3.
//!
//! A feature is the isotopologue of a lighter one when it lies one 13C (or one of the +2 steps: 13C2, 34S, 37Cl, 81Br) above it divided by
//! the charge, within a few ppm, with the same apex (RT within `rt_tol` minutes) and a ratio of `area_win` (raw trace around the apex, no floor) that natural abundance allows. The
//! allowed ratio is the one of an averagine of the same mass, computed with `isoscore::fine_pattern` (the same isotope table as the rest
//! of the program): M+1 over M between a quarter and two and a half times the averagine value; M+2 over M up to the M+2 of the most halogens the mass holds (Br2 1.95, Br3 2.92, Cl4 1.28, never below the old 1.2) and
//! not below a fifth of the averagine value. Chains (M+1 of an M+1) follow the same rule from the previous member. The group is
//! numbered after its lightest member (`iso_group` = position + 1, 0 = alone); isotopologues carry `FLAG_ISOTOPE`; members share the
//! charge. Everything is evidence: a feature that sits one mass unit above a stronger co-eluting ion with the right ratio is grouped,
//! never removed. The rule itself is `mzlab_core::isogroup` (shared with `spectrum get --deconvolve`).

use mzlab_core::isogroup::{self, Peaks, Rule};

use crate::table::{FileFeatures, FLAG_ISOTOPE};
use crate::trace_base::filled;
use mzlab_core::error::Result;

#[derive(Clone)]
pub struct IsoParams {
    pub max_charge: i32,
    pub rt_tol: f64,
    /// Tolerance of m/z, ppm or minus Da (`axis::half`); in Da (unit resolution) only the steps +1 and +2 are looked for.
    pub tol_ppm: f64,
    /// The old cap of 1.2 on M+2/M (two bromines) in place of the bound from the halogens the mass allows; off by default.
    pub legacy_plus2_cap: bool,
}

/// The derived text, with `legacy_plus2_cap` written only when on: the recipe fingerprint of the default stays the same.
impl std::fmt::Debug for IsoParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("IsoParams");
        d.field("max_charge", &self.max_charge)
            .field("rt_tol", &self.rt_tol)
            .field("tol_ppm", &self.tol_ppm);
        if self.legacy_plus2_cap {
            d.field("legacy_plus2_cap", &true);
        }
        d.finish()
    }
}

impl Default for IsoParams {
    fn default() -> Self {
        IsoParams {
            max_charge: 3,
            rt_tol: 0.05,
            tol_ppm: 5.0,
            legacy_plus2_cap: false,
        }
    }
}

/// Group the isotopologues of the table: fills `iso_group`, `charge` and `FLAG_ISOTOPE` (the rule of `mzlab_core::isogroup`, shared with the charge
/// deconvolution of one spectrum).
pub fn group(f: &mut FileFeatures, p: &IsoParams) -> Result<()> {
    let n = f.len();
    // the memory of the two columns is asked first, as before: a table too big for the budget fails here
    let (_, _) = (filled(n, 0i8)?, filled(n, 0u32)?);
    let rule = Rule {
        max_charge: p.max_charge,
        rt_tol: p.rt_tol,
        tol: p.tol_ppm,
        legacy_plus2_cap: p.legacy_plus2_cap,
        neg: false,
    };
    let g = isogroup::group(
        &Peaks {
            mz: &f.mz,
            rt: &f.rt,
            area: &f.area_win,
        },
        &rule,
    );
    for (j, c) in g.child.iter().enumerate() {
        if *c {
            f.flags[j] |= FLAG_ISOTOPE;
        }
    }
    f.iso_group = g.gid;
    f.charge = g.charge;
    Ok(())
}

#[cfg(test)]
#[path = "isotopes_tests.rs"]
mod tests;
