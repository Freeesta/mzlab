//! Probabilistic quotient normalisation: a dilution is undone even when one file carries a large feature the others lack (where the total area fails),
//! the reference is the QC files when there are some, and the method is saved as `{"method":"pqn"}` and read back.
use mzlab_core::json::parse;
use mzlab_feat::norm::{self, Method};
use mzlab_feat::samples::{propose, Sample};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};
use mzlab_feat::view;

/// Six rows over three files: the second file is the first at half the concentration; the sixth row is only in the third file, large.
fn table(areas: &[[f64; 3]]) -> Aligned {
    let mut t = Aligned::with_capacity(3, areas.len());
    for (i, row) in areas.iter().enumerate() {
        t.mz.push(200.0 + 10.0 * i as f64);
        t.rt.push(5.0 + i as f64);
        for &a in row {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(5.0 + i as f32);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    t
}

fn samples(kinds: [&str; 3]) -> Vec<Sample> {
    let files: Vec<(String, String)> = ["a.mzML", "b.mzML", "c.mzML"]
        .iter()
        .map(|n| (n.to_string(), "00".repeat(32)))
        .collect();
    let mut s = propose(&files);
    for (x, k) in s.iter_mut().zip(kinds) {
        x.kind = k.to_string();
    }
    s
}

// Worked by hand. Totals 200, 200, 400 (units of 1e5): target = mean = 266.67, so the scales are 4/3, 4/3, 2/3. Reference profile (median of the two QC files
// after their scale) = 13.33, 26.67, 40, 53.33, 133.33; the third file's quotients are all 0.25, so its factor is (2/3) / 0.25 = 8/3. The sixth row has no
// reference and takes no part. The QC files have quotient 1, factor 4/3.
const ROWS: [[f64; 3]; 6] = [
    [10.0, 10.0, 5.0],
    [20.0, 20.0, 10.0],
    [30.0, 30.0, 15.0],
    [40.0, 40.0, 20.0],
    [100.0, 100.0, 50.0],
    [0.0, 0.0, 300.0],
];

#[test]
fn a_dilution_is_undone_where_the_total_area_is_not() {
    let (t, s) = (table(&ROWS), samples(["qc", "qc", "sample"]));
    let pqn = norm::factors(&t, &s, &Method::Pqn).unwrap();
    for (g, w) in pqn.iter().zip([4.0 / 3.0, 4.0 / 3.0, 8.0 / 3.0]) {
        assert!((g - w).abs() < 1e-12, "{pqn:?}");
    }
    // the same feature reads the same in the diluted file
    let v = view::build(&t, &s, &Method::Pqn, &[]).unwrap();
    let (a, c) = (v.area_at(&t, 0, 0).unwrap(), v.area_at(&t, 0, 2).unwrap());
    assert!((a - c).abs() < 1e-9 * a, "{a} against {c}");
    // the total area is thrown off by the large feature of the third file
    let sum = norm::factors(&t, &s, &Method::Sum).unwrap();
    assert!((sum[2] * 5.0 - sum[0] * 10.0).abs() > 1.0, "{sum:?}");
}

#[test]
fn without_qc_files_every_file_that_decides_makes_the_reference() {
    let (t, s) = (table(&ROWS), samples(["sample", "sample", "sample"]));
    let f = norm::factors(&t, &s, &Method::Pqn).unwrap();
    // reference = median of the three scaled files; the diluted file keeps a factor above the others' and every factor is finite
    assert!(f.iter().all(|x| x.is_finite() && *x > 0.0), "{f:?}");
    assert!(f[2] > f[0]);
    assert_eq!(f[0].to_bits(), f[1].to_bits());
    // a blank is scaled but does not decide the scale
    let s = samples(["sample", "sample", "blank"]);
    let g = norm::factors(&t, &s, &Method::Pqn).unwrap();
    assert!(g[2].is_finite() && (g[0] - g[1]).abs() < 1e-12);
}

#[test]
fn a_file_with_no_peak_has_no_factor_and_is_listed_unscaled() {
    let rows: Vec<[f64; 3]> = ROWS.iter().map(|r| [r[0], r[1], 0.0]).collect();
    let (t, s) = (table(&rows), samples(["qc", "qc", "sample"]));
    let f = norm::factors(&t, &s, &Method::Pqn).unwrap();
    assert!(f[0].is_finite() && f[2].is_nan(), "{f:?}");
    let v = view::build(&t, &s, &Method::Pqn, &[]).unwrap();
    assert_eq!(v.unscaled, vec!["c.mzML".to_string()]);
}

#[test]
fn the_method_is_saved_and_read_back() {
    let spec = Method::Pqn.to_json();
    assert_eq!(spec, r#"{"method":"pqn"}"#);
    assert_eq!(
        Method::from_json(&parse(spec.as_bytes()).unwrap()).unwrap(),
        Method::Pqn
    );
    let (t, s) = (table(&ROWS), samples(["qc", "qc", "sample"]));
    let v = view::from_spec(&t, &s, br#"{"normalize":{"method":"pqn"},"filter":[]}"#).unwrap();
    assert_eq!(v.method, Method::Pqn);
    assert!(v
        .spec_json()
        .starts_with(r#"{"normalize":{"method":"pqn"}"#));
}

#[test]
fn distinct_qc_profiles_exclude_the_sample_from_the_reference() {
    // Equal totals isolate the reference choice. QC medians are [3, 3, 4],
    // while including the third file gives [2, 2, 6].
    let t = table(&[[2., 4., 1.], [2., 4., 1.], [6., 2., 8.]]);
    for (kind, expected) in [("qc", 3.0), ("sample", 2.0)] {
        let s = samples([kind, kind, "sample"]);
        let f = norm::factors(&t, &s, &Method::Pqn).unwrap();
        assert!((f[2] - expected).abs() < 1e-12, "{kind}: {f:?}");
    }
}
