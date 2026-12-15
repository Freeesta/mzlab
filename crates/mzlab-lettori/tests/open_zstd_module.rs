//! The `aperti` build without the zstd decoder (the site's module `aperti`): an mzML with plain-zstd arrays gives the error that sends the page to the module `zstd`
//! (`err.file.zstd` with the detail "zstd module", read by lettori-worker.js), and the other zstd terms are still named, never read as plain bytes.
#![cfg(all(feature = "aperti", not(feature = "zstd")))]

mod common;

use common::*;
use mzlab_core::readers::Limits;

fn first_scan(b: Vec<u8>) -> (String, String) {
    let mut l = mzlab_lettori::open(file_set("run.mzML", b), &Limits::sito()).unwrap();
    let e = l.scan(0, 0).map(|_| ()).expect_err("must refuse");
    (e.key.to_string(), format!("{:?}", e.params))
}

#[test]
fn plain_zstd_asks_for_the_zstd_module() {
    let (key, params) = first_scan(mzml_di(&scans(), Cod::Zstd, None));
    assert_eq!(key, "err.file.zstd");
    assert!(params.contains("zstd module"), "{params}");
}

#[test]
fn the_other_zstd_terms_are_named() {
    let (key, params) = first_scan(mzml_di(&scans(), Cod::ZstdTerm("MS:1003781"), None));
    assert_eq!(key, "err.file.mzmlCompression");
    assert!(params.contains("MS:1003781"), "{params}");
}
