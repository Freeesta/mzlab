//! The calibrated range and the LOD/LOQ of one analyte of `quant.curve@1` (methods of `Run`, split from `curve.rs` for its size).

use super::*;

impl Run<'_> {
    /// An internal standard is not fitted; the peaks of it the user left out are logged too (the analytes then get no ratio there).
    pub(super) fn log_is(&mut self, a: &str) {
        self.note(a, "", "not_fitted", "internal_standard", "");
        for (s, why) in self.set.exclusions_of(a) {
            self.note(a, &s, "excluded", "excluded_by_user", &why);
        }
    }

    /// The calibrated range: from the lowest standard above zero (the LLOQ; a zero standard helps the fit but quantifies nothing) to the highest.
    pub(super) fn range(&mut self, a: &str, xs: &[f64], fitted: bool) -> (f64, f64) {
        let min = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::INFINITY, f64::min);
        let lo = min(&mut xs.iter().copied().filter(|x| *x > 0.0));
        let all = min(&mut xs.iter().copied());
        let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if !lo.is_finite() {
            return (all, hi);
        }
        if fitted && all < lo {
            let note = format!("{lo}");
            self.note(a, "", "range_lower", "lowest_nonzero_standard", &note);
        }
        (lo, hi)
    }

    /// LOD and LOQ by both conventions; an ICH value that cannot be computed says why in the log.
    pub(super) fn limits(&mut self, o: &mut Out, a: &str, f: Option<&Fit>, sn_pts: &[(f64, f64)]) {
        let slope = f.map(|f| f.b).filter(|b| *b > 0.0);
        if let Some(f) = f {
            if f.s_yx.is_none() {
                self.note(a, "", "limit_not_computed", "no_degrees_of_freedom", "ich");
            }
            if slope.is_none() {
                let note = format!("{}", f.b);
                self.note(a, "", "limit_not_computed", "slope_not_positive", &note);
            }
        }
        let ich = |k: f64| f.and_then(|f| f.s_yx).zip(slope).map(|(s, b)| k * s / b);
        let sn = |k: f64| f.and(sn_limit(sn_pts, k));
        limits(o, "lod", ich(LOD_K), sn(LOD_SN), ["3.3", "3"]);
        limits(o, "loq", ich(LOQ_K), sn(LOQ_SN), ["10", "10"]);
    }
}
