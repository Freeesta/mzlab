//! Two scan tables are the same rows: shared by the tests that compare the table built straight from a reader with the one read from a text.
#![allow(dead_code)]

use mzlab_core::scantable::{Row, Table};

fn bits(v: Option<f64>) -> Option<u64> {
    v.map(f64::to_bits)
}

/// Every field of the two rows but the bytes of the scan in the mzML (a reader's row has none); the floats by their bits.
pub fn equal(k: usize, a: &Row, b: &Row) {
    assert_eq!(a.level, b.level, "row {k}: level");
    assert_eq!(a.rt.to_bits(), b.rt.to_bits(), "row {k}: rt");
    assert_eq!(a.polarity, b.polarity, "row {k}: polarity");
    assert_eq!(
        a.tic.to_bits(),
        b.tic.to_bits(),
        "row {k}: tic {} vs {}",
        a.tic,
        b.tic
    );
    assert_eq!(a.filter, b.filter, "row {k}: filter");
    assert_eq!(a.profile, b.profile, "row {k}: profile");
    assert_eq!(a.an, b.an, "row {k}: analyzer");
    assert_eq!(a.native, b.native, "row {k}: native id");
    assert_eq!(a.kind, b.kind, "row {k}: kind");
    assert_eq!(
        a.mob.map(|(v, u)| (v.to_bits(), u)),
        b.mob.map(|(v, u)| (v.to_bits(), u)),
        "row {k}: mobility"
    );
    assert_eq!(
        bits(a.resolving_power()),
        bits(b.resolving_power()),
        "row {k}: resolution"
    );
    assert_eq!(
        bits(a.precursor()),
        bits(b.precursor()),
        "row {k}: precursor"
    );
    // the private parts (parent, the precursor detail) by their text, which writes every finite float exactly
    let without = |r: &Row| {
        let mut r = r.clone();
        (r.start, r.end, r.at) = (0, 0, None);
        format!("{r:?}")
    };
    assert_eq!(without(a), without(b), "row {k}");
}

pub fn compare(label: &str, a: &Table, b: &Table) {
    assert_eq!(a.rows.len(), b.rows.len(), "{label}: rows");
    for (k, (x, y)) in a.rows.iter().zip(&b.rows).enumerate() {
        equal(k, x, y);
    }
    assert_eq!(a.hr1, b.hr1, "{label}: hr1");
    // the chromatogram list is the mzML's own: a reader has none
    let run = |t: &Table| {
        crate::mzidx_meta::run_without_list(
            &mzlab_core::json::parse(t.run_json().as_bytes()).unwrap(),
        )
    };
    assert_eq!(run(a), run(b), "{label}: run");
}
