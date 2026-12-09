use super::*;

fn row(grid: u8, lo: u32, hi: u32, apex: u32) -> Row {
    let rt = |s: u32| s as f64 * 0.02;
    Row {
        mz: 400.0,
        rt: rt(apex),
        n: hi - lo + 1,
        height: 1e6,
        area: 1.0,
        apex,
        lo,
        hi,
        left: rt(lo),
        right: rt(hi),
        long: false,
        broad: false,
        grid,
    }
}

// Same ion on both grids, apexes 0.4 min apart and edges that do not contain each other: the old test keeps both.
fn pair() -> Vec<Row> {
    vec![row(0, 100, 160, 110), row(1, 130, 190, 150)]
}

#[test]
fn overlapping_scans_merge_only_when_asked() {
    let kept = |overlap| {
        let keep = merge_grids(&pair(), MassAxis::Ppm, overlap, crate::axis::LR_TOUCH).unwrap();
        keep.iter().filter(|k| **k).count()
    };
    assert_eq!(kept(0.0), 2);
    // 31 of the 61 scans of the shorter trace are shared
    assert_eq!(kept(0.5), 1);
    assert_eq!(kept(0.9), 2);
}

fn at(mz: f64, height: f64) -> Row {
    Row {
        mz,
        height,
        ..row(0, 100, 160, 110)
    }
}

#[test]
fn a_real_side_lobe_is_marked_but_a_fine_structure_step_is_not() {
    let tall = at(400.0, 1e8);
    // 50 ppm away: a lobe
    let lobe = at(400.0 * (1.0 + 50e-6), 1e5);
    let on = fourier_artefacts(&[tall.clone(), lobe]).unwrap();
    assert_eq!(on, vec![false, true]);
    // 200 ppm window at m/z 300: 20 ppm = 6 mDa, the 15N-13C step 6.326 mDa falls inside it
    let tall = at(300.0, 1e8);
    let n15 = at(300.0 + 0.006326, 1e5);
    assert!(((n15.mz - tall.mz) / tall.mz * 1e6) > 20.0);
    assert_eq!(fourier_artefacts(&[tall, n15]).unwrap(), vec![false, false]);
}

#[test]
fn fine_structure_steps_of_the_isotopes_are_recognised_by_charge() {
    assert!(fine_structure(0.006326, 300.0));
    assert!(fine_structure(-0.003968, 300.0));
    assert!(fine_structure(0.010914 / 2.0, 300.0));
    assert!(!fine_structure(0.0125, 300.0));
}
