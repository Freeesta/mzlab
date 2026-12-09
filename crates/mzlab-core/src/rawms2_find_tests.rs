//! Tests of `raw ms2 find` on a synthetic index of five product-ion scans: one with a fragment and a loss planted, one with the fragment only, one with
//! the loss only, one with the fragment too weak, one with none; and the text form of the question.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;
use crate::idxread::Index;
use crate::json::{parse, Value};
use crate::mzml::Spectrum;
use crate::mzmlwrite::{Header, MzmlWriter};

const FRAG: f64 = 91.0542;
const FRAG2: f64 = 65.0386;
const CO2: f64 = 43.98983;

/// (precursor, peaks (m/z, intensity)) of each scan, one per minute from 1.0.
fn scans() -> Vec<(f64, Vec<(f64, f32)>)> {
    vec![
        // fragment 91.0542 at 35 %, fragment 65.0386 at 20 %, a loss of CO2 (precursor 250.0 -> 206.0102)
        (
            250.0,
            vec![(65.0386, 200.0), (91.0542, 350.0), (206.0102, 1000.0)],
        ),
        // the fragment only, 2 ppm off, at 80 %
        (180.5, vec![(91.0544, 800.0), (120.2, 1000.0)]),
        // the loss only: precursor 300.1, peak 256.1102
        (300.1, vec![(256.1102, 500.0), (150.0, 1000.0)]),
        // the fragment at 2 % of the base peak
        (210.0, vec![(91.0542, 20.0), (170.0, 1000.0)]),
        (220.0, vec![(100.0, 900.0), (111.1, 1000.0)]),
    ]
}

fn mzidx() -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "r".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(20).unwrap();
    for (i, (p, peaks)) in scans().into_iter().enumerate() {
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 2,
            rt: 1.0 + i as f64,
            polarity: 1,
            precursor: Some(p),
            mz: peaks.iter().map(|x| x.0).collect(),
            intensity: peaks.iter().map(|x| x.1).collect(),
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    let b = w.finish().unwrap();
    let mut src = b.clone();
    let p = crate::upload::prepare(&mut src, b.len() as u64, "r.mzML").unwrap();
    crate::mzidx::build_mzml_to_vec(&p.table, &b, 64 << 20)
        .unwrap()
        .0
}

fn route(query: &str) -> crate::Result<Value> {
    let idx = mzidx();
    let n = idx.len() as u64;
    let mut r = Routes::new(Index::open(idx, n).unwrap());
    let t = crate::rawinfo::handle(&mut r, "/api/rawms2", &Query::parse(query))?.unwrap();
    Ok(parse(t.as_bytes()).unwrap())
}

fn scan_ids(v: &Value) -> Vec<i64> {
    v.get("rows")
        .unwrap()
        .arr()
        .iter()
        .map(|r| r.get("scan").unwrap().f64().unwrap() as i64)
        .collect()
}

#[test]
fn a_fragment_lists_the_scans_that_hold_it_strongest_first() {
    let v = route(&format!("op=find&frag={FRAG}")).unwrap();
    // the 80 % scan, then the 35 % one; the 2 % scan is under the default 5 %
    assert_eq!(scan_ids(&v), vec![1, 0], "{v:?}");
    let s = v.get("summary").unwrap();
    assert_eq!(s.get("n_scans").unwrap().f64(), Some(5.0));
    assert_eq!(s.get("n_matches").unwrap().f64(), Some(2.0));
    let h = &v.get("rows").unwrap().arr()[0].get("hits").unwrap().arr()[0];
    assert_eq!(h.get("kind").unwrap().str(), Some("frag"));
    assert_eq!(h.get("rel").unwrap().f64(), Some(80.0));
    assert!(
        (h.get("error_ppm").unwrap().f64().unwrap() - 2.2).abs() < 0.1,
        "{h:?}"
    );
    assert_eq!(v.get("min_rel").unwrap().f64(), Some(5.0));
}

#[test]
fn the_share_asked_changes_the_answer() {
    let v = route(&format!("op=find&frag={FRAG}&min_rel=1")).unwrap();
    assert_eq!(scan_ids(&v), vec![1, 0, 3]);
    let v = route(&format!("op=find&frag={FRAG}&min_rel=50")).unwrap();
    assert_eq!(scan_ids(&v), vec![1]);
}

#[test]
fn two_fragments_must_both_be_in_the_scan() {
    let v = route(&format!("op=find&frag={FRAG},{FRAG2}")).unwrap();
    assert_eq!(scan_ids(&v), vec![0]);
    let hits = v.get("rows").unwrap().arr()[0].get("hits").unwrap().arr();
    assert_eq!(hits.len(), 2);
    // the row is ordered by its weakest peak
    assert_eq!(
        v.get("rows").unwrap().arr()[0]
            .get("rel_min")
            .unwrap()
            .f64(),
        Some(20.0)
    );
}

#[test]
fn a_loss_is_the_precursor_minus_the_peak() {
    let v = route(&format!("op=find&loss={CO2}")).unwrap();
    assert_eq!(scan_ids(&v), vec![0, 2], "{v:?}");
    let h = &v.get("rows").unwrap().arr()[0].get("hits").unwrap().arr()[0];
    assert_eq!(h.get("kind").unwrap().str(), Some("loss"));
    assert!((h.get("mz").unwrap().f64().unwrap() - 206.0102).abs() < 1e-6);
    // a loss and a fragment together: only the scan with both
    let v = route(&format!("op=find&frag={FRAG}&loss={CO2}")).unwrap();
    assert_eq!(scan_ids(&v), vec![0]);
}

#[test]
fn the_text_form_reads_numbers_formulas_and_ions() {
    assert_eq!(
        scan_ids(&route("op=find&frag=C7H7%2B,65.0386").unwrap()),
        vec![0]
    );
    assert_eq!(scan_ids(&route("op=find&loss=CO2").unwrap()), vec![0, 2]);
    let a = route("op=find&q=frag%2091.0542%2065.0386").unwrap();
    assert_eq!(scan_ids(&a), vec![0]);
    let b = route("op=find&q=nl%20CO2").unwrap();
    assert_eq!(scan_ids(&b), vec![0, 2]);
    // C7H7+ is the tropylium ion: 91.0542 once the electron is taken off
    let c = route("op=find&q=fragment%20C7H7%2B").unwrap();
    assert_eq!(scan_ids(&c), vec![1, 0]);
    let d = route("op=find&q=product%2091.0542%20loss%2043.98983").unwrap();
    assert_eq!(scan_ids(&d), vec![0]);
    assert_eq!(read_text("frag 91,0542").unwrap().0, vec![91.0542]);
}

#[test]
fn a_window_and_the_tolerance_are_kept() {
    let v = route(&format!("op=find&frag={FRAG}&rt=0.5,1.5")).unwrap();
    assert_eq!(scan_ids(&v), vec![0]);
    // 0.0001 Da leaves out the peak that is 0.0002 off
    let v = route(&format!("op=find&frag={FRAG}&tol=0.0001")).unwrap();
    assert_eq!(scan_ids(&v), vec![0]);
    assert_eq!(
        v.get("tolerance").unwrap().get("source").unwrap().str(),
        Some("user")
    );
    let v = route(&format!("op=find&frag={FRAG}&limit=1")).unwrap();
    assert_eq!(scan_ids(&v), vec![1]);
    assert_eq!(
        v.get("summary").unwrap().get("n_matches").unwrap().f64(),
        Some(2.0)
    );
}

#[test]
fn a_question_with_nothing_to_look_for_is_refused() {
    for q in [
        "op=find",
        "op=find&frag=abc",
        "op=find&frag=-5",
        "op=find&q=91.0542",
        "op=find&q=frag%20xyz%2B%2B",
        "op=find&frag=91&min_rel=150",
        "op=find&frag=91&q=frag%2092",
    ] {
        assert!(route(q).is_err(), "{q} was accepted");
    }
}
