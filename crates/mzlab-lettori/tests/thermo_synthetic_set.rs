#![cfg(feature = "thermo")]
//! Every file of the synthetic `.raw` set (`mzlab_rawsynth::set`, the files compared with msconvert on the owner's Mac) opens, keeps the MS level of
//! each scan of its first run and decodes every scan. Invented numbers.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]
use mzlab_core::readers::{FileSet, Limits, Member};

#[test]
fn every_file_of_the_set_opens_with_its_levels() {
    let files = mzlab_rawsynth::set::files();
    assert!(files.len() >= 10, "{} files", files.len());
    for f in files {
        let set = FileSet {
            members: vec![Member {
                name: f.name.into(),
                dim: f.bytes.len() as u64,
                data: Box::new(f.bytes),
                sha1: None,
            }],
        };
        let mut l = mzlab_lettori::open(set, &Limits::sito()).unwrap();
        let levels: Vec<u8> = l.index(0).unwrap().iter().map(|s| s.livello).collect();
        if f.levels.is_empty() {
            assert!(!levels.is_empty(), "{}: no scans", f.name);
        } else {
            assert_eq!(levels, f.levels, "{}", f.name);
        }
        for k in 0..levels.len() {
            let s = l.scan(0, k).unwrap();
            assert_eq!(s.mz.len(), s.intensity.len(), "{} scan {k}", f.name);
        }
    }
}
