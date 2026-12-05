//! The per-polarity m/z offset `+:A,-:B` (`mzcal::Spec::Polar`): its text reads and writes back, a bad one is `err.mz.offset.spec`, and on a
//! synthetic file whose positive scans are moved by +0.24 Da and negative scans by -0.12 Da each side measures its own shift, gives the bytes of
//! the single spec on that polarity, names the side it took, and a file with both polarities and no polarity asked is `err.mz.offset.polarity`.
#![allow(clippy::indexing_slicing)]

use mzlab_core::idxread::Index;
use mzlab_core::mzcal::{One, Spec};
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::upload::prepare;

const POS: f64 = 0.24;
const NEG: f64 = -0.12;

/// 120 centroid scans of the ion 200.2 (apex at 3 min); `pols` gives the polarity of scan `i` (`pols[i % len]`), each moved by its shift.
fn index(pols: &[i8]) -> Index<Vec<u8>> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "pol".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(120).unwrap();
    for i in 0..120 {
        let pol = pols[i % pols.len()];
        let x = (i as f64 - 60.0) / 5.0;
        let shift = if pol > 0 { POS } else { NEG };
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: i as f64 * 0.05,
            polarity: pol,
            filter: format!(
                "{} c ESI Q1MS [50.00-400.00]",
                if pol > 0 { "+" } else { "-" }
            ),
            mz: vec![200.2 + shift, 333.3],
            intensity: vec![(5e4 * (-0.5 * x * x).exp() + 30.0) as f32, 25.0],
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    let b = w.finish().unwrap();
    let p = prepare(&mut b.clone(), b.len() as u64, "s.mzML").unwrap();
    let idx = build_mzml_to_vec(&p.table, &b, 64 << 20).unwrap().0;
    let n = idx.len() as u64;
    Index::open(idx, n).unwrap()
}

#[test]
fn the_text_reads_and_writes_back() {
    let s = Spec::parse("+:auto:200.2@3,-:-0.12").unwrap();
    assert_eq!(
        s,
        Spec::Polar {
            pos: One::Auto {
                mz: 200.2,
                rt: Some(3.0)
            },
            neg: One::Fixed(-0.12)
        }
    );
    assert_eq!(s.to_string(), "+:auto:200.2@3,-:-0.12");
    assert_eq!(Spec::parse(&s.to_string()).unwrap(), s);
    // either order, a side left out is 0, both 0 is no offset
    assert_eq!(Spec::parse("-:-0.12,+:auto:200.2@3").unwrap(), s);
    assert_eq!(Spec::parse("-:0.1").unwrap().to_string(), "+:0,-:0.1");
    assert_eq!(Spec::parse("+:0,-:0").unwrap(), Spec::Zero);
}

#[test]
fn a_bad_text_is_refused_with_its_key() {
    for (t, key) in [
        ("+:0.1,+:0.2", "err.mz.offset.spec"),
        ("+:", "err.mz.offset.spec"),
        ("+:+:0.1", "err.mz.offset.spec"),
        ("+:0.1,*:0.2", "err.mz.offset.spec"),
        ("+:0.1,", "err.mz.offset.spec"),
        ("-:auto:", "err.mz.offset.spec"),
        ("+:0.9", "err.mz.offset.range"),
    ] {
        assert_eq!(Spec::parse(t).unwrap_err().key, key, "{t}");
    }
}

#[test]
fn each_polarity_measures_its_own_shift_as_the_single_spec_does() {
    let spec = Spec::parse("+:auto:200.2,-:auto:200.2").unwrap();
    let mut idx = index(&[1, -1]);
    for (pol, want) in [(1i8, POS), (-1, NEG)] {
        let got = spec.resolve(&mut idx, Some(pol)).unwrap();
        let single = Spec::parse("auto:200.2")
            .unwrap()
            .resolve(&mut idx, Some(pol))
            .unwrap();
        assert!((got.da - want).abs() < 0.02, "{pol}: {}", got.da);
        assert_eq!((got.da, &got.auto), (single.da, &single.auto));
        assert_eq!(got.side, Some((pol, "asked")));
        let sign = if pol > 0 { "+" } else { "-" };
        assert!(got.evidence_json().ends_with(&format!(
            ",\"polarity\":\"{sign}\",\"polarity_from\":\"asked\"}}"
        )));
        // the single spec writes what it wrote before: no polarity member
        assert!(!single.evidence_json().contains("polarity"));
    }
}

#[test]
fn without_a_polarity_the_side_is_the_files_own_or_an_error_when_it_has_both() {
    let spec = Spec::parse("+:0.2,-:-0.1").unwrap();
    let got = spec.resolve(&mut index(&[-1]), None).unwrap();
    assert_eq!((got.da, got.side), (-0.1, Some((-1, "file"))));
    assert_eq!(
        got.evidence_json(),
        "{\"mode\":\"fixed\",\"polarity\":\"-\",\"polarity_from\":\"file\"}"
    );
    assert!(
        got.line("s").ends_with("(fixed, polarity - from the file)"),
        "{}",
        got.line("s")
    );
    let got = spec.resolve(&mut index(&[1]), None).unwrap();
    assert_eq!((got.da, got.side), (0.2, Some((1, "file"))));
    let e = spec.resolve(&mut index(&[1, -1]), None).unwrap_err();
    assert_eq!(e.key, "err.mz.offset.polarity");
    // a side of 0 still says which side it took
    let got = Spec::parse("-:0.1")
        .unwrap()
        .resolve(&mut index(&[1]), None)
        .unwrap();
    assert_eq!(got.da, 0.0);
    assert!(got.members().contains("\"polarity\":\"+\""));
}
