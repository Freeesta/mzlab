//! A numpress mzML whose spectra take level, polarity and array terms from `referenceableParamGroup`s reads like its twin with the same terms inline.
#![cfg(feature = "aperti")]

mod common;

use common::np_groups::twins;
use common::*;
use mzlab_core::numpress::Np;

#[test]
fn a_grouped_numpress_file_reads_like_its_inline_twin() {
    for (np, zlib) in [(Np::Slof, false), (Np::Pic, true), (Np::Linear, false)] {
        let (inline, grouped) = twins(np, zlib);
        assert!(
            String::from_utf8_lossy(&grouped).contains("referenceableParamGroupRef ref=\"NEG\""),
            "the twin is grouped"
        );
        let (mut a, mut b) = (open(inline), open(grouped));
        let (ia, ib) = (a.index(0).unwrap().to_vec(), b.index(0).unwrap().to_vec());
        assert_eq!(ia.len(), ib.len());
        for (x, y) in ia.iter().zip(&ib) {
            assert_eq!(
                (x.livello, x.polarita, &x.id),
                (y.livello, y.polarita, &y.id)
            );
            assert_eq!(y.polarita, -1);
        }
        for k in 0..ia.len() {
            let (s, t) = (a.scan(0, k).unwrap(), b.scan(0, k).unwrap());
            assert_eq!(
                (s.level, s.polarity, s.precursor, s.profile),
                (t.level, t.polarity, t.precursor, t.profile),
                "scan {k}"
            );
            assert_eq!(s.mz, t.mz, "scan {k} m/z");
            assert_eq!(
                (&s.intensity, &s.wide),
                (&t.intensity, &t.wide),
                "scan {k} intensities"
            );
        }
    }
}
