//! `features.ms2_link` links the MS2 scans of the polarity of the table: a positive table takes the positive scans (and those with no polarity recorded),
//! a negative one the negative scans, a table of no polarity all of them. The file is a synthetic mzML made here: one MS2 scan of each polarity at the m/z of the row.

use mzlab_core::json::parse;
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::upload::prepare;
use mzlab_feat::ms2links::link_text;
use mzlab_feat::store::{write_table_like, Origin};
use mzlab_feat::table::Aligned;

const MZ: f64 = 300.0;

fn scan(index: usize, level: u8, rt: f64, precursor: Option<f64>, polarity: i8) -> Spectrum {
    Spectrum {
        index,
        id: format!("scan={}", index + 1),
        level,
        rt,
        polarity,
        profile: false,
        filter: format!(
            "{} c ESI Full ms{level}",
            if polarity < 0 { "-" } else { "+" }
        ),
        precursor,
        mz: vec![MZ, 500.0],
        intensity: vec![1e6, 1e5],
        wide: None,
    }
}

/// Two MS1 scans, then an MS2 of the ion in each polarity (RT 1.5 and 1.6 min).
fn index() -> Vec<u8> {
    let mut w = MzmlWriter::new(Vec::new(), &Header::default()).unwrap();
    w.open_spectra(4).unwrap();
    w.spectrum(&scan(0, 1, 1.4, None, 1)).unwrap();
    w.spectrum(&scan(1, 2, 1.5, Some(MZ), 1)).unwrap();
    w.spectrum(&scan(2, 1, 1.55, None, -1)).unwrap();
    w.spectrum(&scan(3, 2, 1.6, Some(MZ), -1)).unwrap();
    w.close_spectra().unwrap();
    let bytes = w.finish().unwrap();
    let mut src = bytes.clone();
    let p = prepare(&mut src, bytes.len() as u64, "dda").unwrap();
    build_mzml_to_vec(&p.table, &bytes, 64 << 20).unwrap().0
}

fn table(recipe: &str) -> Vec<u8> {
    let mut t = Aligned::with_capacity(1, 1);
    t.mz.push(MZ);
    t.rt.push(1.55);
    t.area.push(1e5);
    t.height.push(1e4);
    t.apex_rt.push(1.55);
    t.width.push(0.1);
    t.state.push(mzlab_feat::table::CELL_DETECTED);
    t.meta.push(&mzlab_feat::table::RowQ::NONE);
    let o = Origin {
        inputs: vec![("dda.mzML".into(), "00".repeat(32))],
        ..Origin::default()
    };
    write_table_like(&t, recipe, &o)
}

/// `linked_scans` and `other_polarity_scans` of the file for a table of this recipe.
fn counts(recipe: &str) -> (usize, usize) {
    let bytes = index();
    let size = bytes.len() as u64;
    let mut open =
        |_k: usize| -> mzlab_core::error::Result<(Box<dyn mzlab_core::idxread::ReadAt>, u64)> {
            Ok((Box::new(bytes.clone()), size))
        };
    let text = link_text(
        &["dda.mzML".to_string()],
        &mut open,
        &table(recipe),
        None,
        &parse(b"{}").unwrap(),
    )
    .unwrap();
    let v = parse(text.as_bytes()).unwrap();
    let f = v.get("files").unwrap().at(0).unwrap();
    let n = |k: &str| f.get(k).unwrap().f64().unwrap() as usize;
    (n("linked_scans"), n("other_polarity_scans"))
}

#[test]
fn a_table_takes_the_ms2_scans_of_its_own_polarity_and_counts_the_others() {
    // (linked, skipped): the scan of the other polarity is counted, never linked; a table of no polarity skips nothing
    assert_eq!(counts("detect: polarity: Some(1)"), (1, 1));
    assert_eq!(counts("detect: polarity: Some(-1)"), (1, 1));
    assert_eq!(counts("detect: polarity: None"), (2, 0));
}
