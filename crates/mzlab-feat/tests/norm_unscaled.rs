//! A file with no normalisation factor (NaN) is never read or written as area 0: the exports leave its cell empty, the blank rule and the
//! subtraction leave an unscaled blank out and the counts name every unscaled file. Table: two samples and a blank without the standard.
mod version_free;
use version_free::version_free;

use mzlab_feat::export::{csv_full, csv_semicolon, quant, Ctx};
use mzlab_feat::filters::Rule;
use mzlab_feat::filters_blank::{BlankOpts, Quantity};
use mzlab_feat::norm::{Method, Reference};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::samples::{propose, Sample};
use mzlab_feat::store::Origin;
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};
use mzlab_feat::view::{self, View};

/// Row 0 is the standard (absent in the blank), row 1 a contaminant ten times higher in the blank. Factors: 1.5, 0.75, NaN.
fn table() -> (Aligned, Vec<Sample>) {
    let names: Vec<(String, String)> = (0..3)
        .map(|k| (format!("f{k}.mzML"), "00".repeat(32)))
        .collect();
    let mut s = propose(&names);
    for (x, k) in s.iter_mut().zip(["sample", "sample", "blank"]) {
        x.kind = k.into();
    }
    let mut t = Aligned::with_capacity(3, 2);
    for (row, cells) in [[1e6, 2e6, 0.0], [6e4, 6e4, 6e5]].iter().enumerate() {
        t.mz.push(100.0 + row as f64);
        t.rt.push(5.0);
        for &a in cells {
            t.area.push(a);
            t.height.push(if a > 0.0 { 1e5 } else { 0.0 });
            t.apex_rt.push(5.0);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    (t, s)
}

fn view_of(t: &Aligned, s: &[Sample], q: Quantity, subtract: bool) -> View {
    let m = Method::Istd(Reference::Id(t.id(0)));
    let o = BlankOpts {
        quantity: q,
        subtract,
        ..BlankOpts::default()
    };
    view::build(t, s, &m, &[Rule::BlankWith(2.0, o)]).unwrap()
}

#[test]
fn exports_leave_the_unscaled_cell_empty() {
    let (t, s) = table();
    let v = view::build(&t, &s, &Method::Istd(Reference::Id(t.id(0))), &[]).unwrap();
    assert!(v.factors[2].is_nan());
    let c = Ctx {
        table: &t,
        samples: &s,
        view: Some(&v),
        table_sha256: "",
        polarity: 1,
    };
    let full = csv_full(&c, false);
    assert!(
        full.lines()
            .nth(2)
            .unwrap()
            .ends_with(",90000,100000,DETECTED,45000,100000,DETECTED,,100000,DETECTED"),
        "{full}"
    );
    assert!(
        quant(&c).lines().nth(2).unwrap().ends_with(",90000,45000,"),
        "{}",
        quant(&c)
    );
    assert!(
        csv_semicolon(&c)
            .lines()
            .nth(2)
            .unwrap()
            .ends_with(";DETECTED;;DETECTED"),
        "{}",
        csv_semicolon(&c)
    );
}

#[test]
fn the_blank_rule_leaves_an_unscaled_blank_out() {
    let (t, s) = table();
    let v = view_of(&t, &s, Quantity::NormArea, false);
    // no scaled blank is left: the level is 0 and the evidence names the file; the row is not judged against a fake clean blank silently
    let counts = v.counts_json();
    assert!(
        counts.contains("\"unscaled\":{\"total\":1,\"files\":[\"f2.mzML\"]}"),
        "{counts}"
    );
    assert!(
        counts.contains("\"unscaled_blank\":{\"total\":1,\"files\":[\"f2.mzML\"]}"),
        "{counts}"
    );
}

#[test]
fn the_subtraction_keeps_an_unscaled_cell_unavailable() {
    // files: sample, scaled blank (has the standard), unscaled dark file (no standard); the dark file is cut by all blanks
    let names: Vec<(String, String)> = (0..3)
        .map(|k| (format!("f{k}.mzML"), "00".repeat(32)))
        .collect();
    let mut s = propose(&names);
    for (x, k) in s.iter_mut().zip(["sample", "blank", "dark"]) {
        x.kind = k.into();
    }
    let mut t = Aligned::with_capacity(3, 2);
    for (row, cells) in [[1e6, 1e6, 0.0], [6e4, 1e4, 6e5]].iter().enumerate() {
        t.mz.push(100.0 + row as f64);
        t.rt.push(5.0);
        for &a in cells {
            t.area.push(a);
            t.height.push(1e5);
            t.apex_rt.push(5.0);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    let v = view_of(&t, &s, Quantity::NormArea, true);
    assert!(v.factors[2].is_nan());
    assert!(v.area_at(&t, 1, 2).unwrap().is_nan());
    assert!(v.area_at(&t, 1, 0).unwrap().is_finite());
}

/// The committed `.mzfeat` of the three-file table (the parity test in tests/test_norm_unscaled_wasm.py reads it); regenerate it with
/// `MZLAB_WRITE_FIXTURE=1 cargo test -p mzlab-feat --test norm_unscaled fixture`.
#[test]
fn the_committed_table_is_the_one_of_these_tests() {
    let (t, _) = table();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/unscaled/unscaled.mzfeat");
    if std::env::var("MZLAB_WRITE_FIXTURE").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            version_free(&mzlab_feat::store::write_table(
                &t,
                &Recipe::default(),
                &Origin::default(),
            )),
        )
        .unwrap();
    }
    assert_eq!(
        std::fs::read(&path).unwrap(),
        version_free(&mzlab_feat::store::write_table(
            &t,
            &Recipe::default(),
            &Origin::default()
        ))
    );
}
