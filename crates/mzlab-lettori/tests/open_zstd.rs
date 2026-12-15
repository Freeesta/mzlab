//! An mzML with plain-zstd arrays (MS:1003780) opens with the exact values of the file; the other zstd terms are refused by name (MZML-ZSTD).
#![cfg(all(feature = "aperti", feature = "zstd"))]

mod common;

use common::*;
use mzlab_core::readers::Limits;

fn open(name: &str, b: Vec<u8>) -> Result<Box<dyn mzlab_core::readers::Reader>, String> {
    mzlab_lettori::open(file_set(name, b), &Limits::sito())
        .map_err(|e| format!("{} {:?}", e.key, e.params))
}

#[test]
fn plain_zstd_arrays_give_the_exact_values() {
    let scan = scans();
    let mut z = open("run.mzML", mzml_di(&scan, Cod::Zstd, None)).unwrap();
    assert_eq!(z.samples()[0].scansioni, scan.len());
    for (k, x) in scan.iter().enumerate() {
        let s = z.scan(0, k).unwrap();
        assert_eq!(s.mz, x.mz, "scan {k} m/z");
        assert_eq!(
            s.wide.as_deref().unwrap_or(&[]),
            &x.intensities[..],
            "scan {k} intensities"
        );
    }
}

#[test]
fn a_zstd_term_that_is_not_read_yet_is_named_never_read_as_plain() {
    for term in ["MS:1003781", "MS:1003782", "MS:1003783"] {
        let b = mzml_di(&scans(), Cod::ZstdTerm(term), None);
        let r = open("run.mzML", b).and_then(|mut l| {
            l.scan(0, 0)
                .map(|_| ())
                .map_err(|e| format!("{} {:?}", e.key, e.params))
        });
        let e = r.expect_err("must refuse");
        assert!(
            e.contains("err.file.mzmlCompression") && e.contains(term),
            "{term}: {e}"
        );
    }
}
