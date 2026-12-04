//! `kin-series/1`: per condition and time the replicates with area and height, normalised to the row maximum, the mean, sample SD and n of the measured replicates, `absent` as a
//! point at 0 and `na` as no number. Synthetic table only.

use mzlab_core::json::{parse, Value};
use mzlab_feat::kin_series::kin_series;
use mzlab_feat::samples::{propose, Sample};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED, CELL_FILLED, CELL_NA};

/// Four files of one condition: t=0 (2 replicates), t=10 (2 replicates); one row. `cells` = (area, height, state) per file.
fn table(cells: [(f64, f32, u8); 4]) -> Aligned {
    let mut t = Aligned::with_capacity(4, 1);
    t.mz.push(250.0);
    t.rt.push(4.0);
    for (a, h, s) in cells {
        t.area.push(a);
        t.height.push(h);
        t.apex_rt.push(4.0);
        t.width.push(0.1);
        t.state.push(s);
    }
    t
}

fn samples() -> Vec<Sample> {
    let f: Vec<(String, String)> = [
        "a_0min_1.mzML",
        "a_0min_2.mzML",
        "a_10min_1.mzML",
        "a_10min_2.mzML",
    ]
    .iter()
    .map(|n| (n.to_string(), "00".repeat(32)))
    .collect();
    let mut s = propose(&f);
    for (x, t) in s.iter_mut().zip([0.0, 0.0, 10.0, 10.0]) {
        x.kind = "sample".into();
        x.time_min = Some(t);
        x.group = "treated".into();
    }
    s
}

fn doc(t: &Aligned, s: &[Sample]) -> Value {
    parse(kin_series(t, s, 1, "t.mzfeat").unwrap().as_bytes()).unwrap()
}

fn point<'a>(v: &'a Value, i: usize) -> &'a Value {
    &v.get("conditions").unwrap().arr()[0]
        .get("points")
        .unwrap()
        .arr()[i]
}

#[test]
fn mean_sd_n_and_the_normalisation_are_the_row_maximum() {
    let t = table([
        (100.0, 10.0, CELL_DETECTED),
        (300.0, 30.0, CELL_FILLED),
        (400.0, 40.0, CELL_DETECTED),
        (400.0, 40.0, CELL_DETECTED),
    ]);
    let v = doc(&t, &samples());
    assert_eq!(v.get("schema").unwrap().str(), Some("kin-series/1"));
    assert_eq!(
        v.get("norm").unwrap().get("area").unwrap().f64(),
        Some(400.0)
    );
    let p0 = point(&v, 0).get("area").unwrap();
    assert_eq!(p0.get("n").unwrap().f64(), Some(2.0));
    assert_eq!(p0.get("mean").unwrap().f64(), Some(200.0));
    let sd = p0.get("sd").unwrap().f64().unwrap();
    assert!(
        (sd - 141.4213562373095).abs() < 1e-9,
        "sample sd (n-1): {sd}"
    );
    assert_eq!(p0.get("mean_norm").unwrap().f64(), Some(0.5));
    let reps = point(&v, 0).get("replicates").unwrap().arr();
    assert_eq!(reps[1].get("state").unwrap().str(), Some("filled"));
    assert_eq!(reps[1].get("height_norm").unwrap().f64(), Some(0.75));
    assert!(!v.get("decisions").unwrap().arr().is_empty());
}

#[test]
fn absent_is_a_point_at_zero_and_na_has_no_number() {
    let t = table([
        (0.0, f32::NAN, CELL_ABSENT),
        (0.0, f32::NAN, CELL_ABSENT),
        (50.0, 5.0, CELL_DETECTED),
        (f64::NAN, f32::NAN, CELL_NA),
    ]);
    let v = doc(&t, &samples());
    let a0 = point(&v, 0).get("area").unwrap();
    assert_eq!(a0.get("state").unwrap().str(), Some("absent"));
    assert_eq!(a0.get("mean").unwrap().f64(), None);
    assert_eq!(a0.get("mean_norm").unwrap().f64(), Some(0.0));
    let reps = point(&v, 0).get("replicates").unwrap().arr();
    assert_eq!(reps[0].get("area_norm").unwrap().f64(), Some(0.0));
    let a1 = point(&v, 1).get("area").unwrap();
    assert_eq!(
        (a1.get("n").unwrap().f64(), a1.get("sd").unwrap().f64()),
        (Some(1.0), None)
    );
    let na = &point(&v, 1).get("replicates").unwrap().arr()[1];
    assert_eq!(na.get("state").unwrap().str(), Some("na"));
    assert!(na.get("area_norm").unwrap().is_null());
}

#[test]
fn a_file_without_a_time_is_listed_and_a_missing_row_is_an_error() {
    let t = table([(1.0, 1.0, CELL_DETECTED); 4]);
    let mut s = samples();
    s[3].time_min = None;
    let v = doc(&t, &s);
    assert_eq!(v.get("skipped").unwrap().arr().len(), 1);
    assert!(kin_series(&t, &samples(), 4_000_000, "").is_err());
}
