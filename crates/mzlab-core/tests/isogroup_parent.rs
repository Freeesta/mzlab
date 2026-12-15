//! `isogroup::group`: a parent must have a strictly lower m/z. Synthetic peaks, numbers invented.

use mzlab_core::isogroup::{group, Peaks, Rule};

fn rule(tol: f64) -> Rule {
    Rule {
        max_charge: 1,
        rt_tol: 1.0,
        tol,
        legacy_plus2_cap: false,
        neg: false,
    }
}

#[test]
fn a_peak_of_the_same_mz_is_no_parent_even_in_a_wide_window() {
    // a window of 5 Da around 499 reaches the peak of m/z 500 itself; the area ratio of 0.3 is a plausible M+1 over M
    let (mz, rt, area) = ([500.0, 500.0], [1.0f32, 1.0], [1.0e6, 3.0e5]);
    let peaks = Peaks {
        mz: &mz,
        rt: &rt,
        area: &area,
    };
    let g = group(&peaks, &rule(-5.0));
    assert_eq!(g.child, vec![false, false]);
    assert_eq!(g.gid, vec![0, 0]);
}

#[test]
fn a_lighter_peak_one_isotope_step_below_is_still_the_parent() {
    let (mz, rt, area) = ([500.0, 501.00335], [1.0f32, 1.0], [1.0e6, 3.0e5]);
    let peaks = Peaks {
        mz: &mz,
        rt: &rt,
        area: &area,
    };
    let g = group(&peaks, &rule(-0.01));
    assert_eq!(g.child, vec![false, true]);
    assert_eq!(g.charge, vec![1, 1]);
}
