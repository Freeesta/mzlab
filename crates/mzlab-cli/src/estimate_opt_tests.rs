//! The pieces of `estimate --optimize` that need no file: the subset rule, the weights, the score and the grid.

use super::{grid, subset, Center};
use crate::estimate_cmd::opt_score::{parts, score, Weights};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};

fn roles(text: &str) -> Vec<String> {
    text.split(' ').map(String::from).collect()
}

#[test]
fn the_subset_takes_the_blank_and_the_qc_first_then_spreads_the_rest() {
    let r = roles("sample sample sample sample sample sample blank qc");
    assert_eq!(
        subset(&r, 4),
        vec![0, 5, 6, 7],
        "blank, qc, then two files spread over the rest, ends included"
    );
    assert_eq!(subset(&r, 2), vec![6, 7]);
    assert_eq!(
        subset(&r, 20),
        (0..8).collect::<Vec<_>>(),
        "never more than the files there are"
    );
    assert_eq!(subset(&roles("sample sample sample"), 1), vec![0]);
}

#[test]
fn the_weights_name_their_components_and_refuse_the_rest() {
    let w = Weights::parse("shape=2,blank=0").unwrap();
    assert_eq!((w.shape, w.blank, w.rows), (2.0, 0.0, 1.0));
    assert_eq!(Weights::parse("").unwrap(), Weights::default());
    for bad in ["shap=1", "shape", "shape=-1", "shape=x"] {
        assert!(Weights::parse(bad).is_err(), "{bad}");
    }
}

fn table(rows: &[[f64; 3]]) -> Aligned {
    let mut t = Aligned::with_capacity(3, rows.len());
    for (i, areas) in rows.iter().enumerate() {
        t.mz.push(200.0 + i as f64);
        t.rt.push(5.0);
        for &a in areas {
            t.area.push(a);
            t.height.push(a as f32);
            t.apex_rt.push(5.0);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    t
}

#[test]
fn the_components_count_the_blank_rows_and_the_qc_cv() {
    // files: blank, qc, qc
    let t = table(&[[0.0, 100.0, 110.0], [50.0, 10.0, 10.0], [0.0, 5.0, 0.0]]);
    let p = parts(&t, &roles("blank qc qc"));
    assert_eq!(p.rows, 3);
    assert_eq!(p.shape, 1.0, "a table without row meta has no gate to fail");
    assert!((p.blank.unwrap() - 1.0 / 3.0).abs() < 1e-12);
    // two rows have two QC peaks: the RSD of 100/110 and 0 for 10/10; the median of the two
    let want = (mzlab_feat::qc_rsd::cv_percent(&[100.0, 110.0]).unwrap() + 0.0) / 2.0;
    assert!((p.cv.unwrap() - want).abs() < 1e-9);
    // no blank and no QC pair: the components are absent, not 0
    let q = parts(&t, &roles("sample sample sample"));
    assert!(q.blank.is_none() && q.cv.is_none());
}

#[test]
fn the_score_is_the_weighted_sum_of_the_printed_components() {
    let t = table(&[[0.0, 100.0, 110.0]]);
    let p = parts(&t, &roles("blank qc qc"));
    let w = Weights::default();
    let cv = p.cv.unwrap() / 100.0;
    assert!((score(&p, 1.0, &w) - (1.0 + 1.0 + 0.0 - 0.0 - cv)).abs() < 1e-12);
    let off = Weights { cv: 0.0, ..w };
    assert!((score(&p, 0.5, &off) - 1.5).abs() < 1e-12);
}

#[test]
fn the_grid_starts_with_the_measured_values_and_changes_one_thing_at_a_time_beyond_the_square() {
    let g = grid(&Center {
        floor: 1000.0,
        min_height: 20000.0,
        ppm: Some(5.0),
    });
    assert_eq!(g[0].label, "measured");
    assert_eq!(
        (g[0].floor, g[0].min_height, g[0].ppm),
        (1000.0, 20000.0, Some(5.0))
    );
    assert_eq!(g.len(), 1 + (3 * 4 - 1) + 2 + 2);
    let da = grid(&Center {
        floor: 1000.0,
        min_height: 20000.0,
        ppm: None,
    });
    assert_eq!(
        da.len(),
        g.len() - 2,
        "on the Da axis the tolerance is not tried"
    );
}
