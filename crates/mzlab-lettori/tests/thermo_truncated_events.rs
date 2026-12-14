#![cfg(feature = "thermo")]
//! A truncated Thermo `.raw` whose `scan_index` was shortened by `kept_prefix` while its 1:1 `ScanEvents` table stays whole
//! must compare `scan_events.len()` against `declared_scans`, not the truncated `scan_index.len()` (`#4932`).
//! Otherwise `event_slot` misclassifies the file as using a compact class table and scrambles level, polarity, filter, and precursor.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use mzlab_core::readers::{FileSet, Limits, Member, Reader};
use mzlab_lettori_wasm::session::Sessions;
use mzlab_wasm::external::{ExternalReader, Module};
use opentfraw::RawFileReader;

mod common_thermo_hr;

struct ViaSession {
    s: Sessions,
    h: u32,
}

#[rustfmt::skip]
impl Module for ViaSession {
    fn samples(&mut self) -> mzlab_core::Result<String> { self.s.samples(self.h) }
    fn protocol(&mut self) -> mzlab_core::Result<u32> { Ok(mzlab_core::transport::PROTOCOLLO) }
    fn index(&mut self, c: usize) -> mzlab_core::Result<Vec<u8>> { self.s.index(self.h, c) }
    fn scan(&mut self, c: usize, k: usize) -> mzlab_core::Result<Vec<u8>> { self.s.scan(self.h, c, k) }
    fn scan_extra(&mut self, c: usize, k: usize) -> mzlab_core::Result<Vec<u8>> { self.s.scan_extra(self.h, c, k) }
    fn row_extra(&mut self, c: usize, k: usize) -> mzlab_core::Result<Vec<u8>> { self.s.row_extra(self.h, c, k) }
    fn scan_header(&mut self, c: usize, k: usize) -> mzlab_core::Result<String> { self.s.scan_header(self.h, c, k) }
    fn chromatograms(&mut self, c: usize) -> mzlab_core::Result<String> { self.s.chromatograms(self.h, c) }
    fn chromatogram(&mut self, c: usize, id: &str) -> mzlab_core::Result<String> { self.s.chromatogram(self.h, c, id) }
    fn method(&mut self, c: usize) -> mzlab_core::Result<String> { self.s.method(self.h, c) }
    fn file_header(&mut self, c: usize) -> mzlab_core::Result<String> { self.s.file_header(self.h, c) }
}

fn set(b: Vec<u8>) -> FileSet {
    FileSet {
        members: vec![Member {
            name: "trunc.raw".into(),
            dim: b.len() as u64,
            data: Box::new(b),
            sha1: None,
        }],
    }
}

#[test]
fn truncated_one_to_one_events_keep_exact_level_polarity_filter_and_precursor() {
    let d = common_thermo_hr::folder("trunc_events");
    let f = d.join("hr.raw");
    common_thermo_hr::generate(
        &f,
        &[
            "--scans",
            "12",
            "--peaks",
            "20",
            "--ms2",
            "2",
            "--ms2-peaks",
            "8",
            "--trailer",
            "30",
            "--dda",
            "--seed",
            "19",
        ],
    );
    let intact = std::fs::read(&f).unwrap();
    let _ = std::fs::remove_dir_all(&d);

    let intact_raw = RawFileReader::open(std::io::Cursor::new(&intact)).unwrap();
    assert_eq!(intact_raw.num_scans, 12);
    assert_eq!(intact_raw.declared_scans, 12);
    assert_eq!(intact_raw.scan_events.len(), 12);

    // Patch scan_index entries 6..12 so entry 4 keeps its next-entry offset and kept_prefix truncates scan_index to 5 while ScanEvents stays 12 entries long.
    let mut trunc = intact.clone();
    let idx_addr = intact_raw.run_header.scan_index_addr as usize;
    let entry_size = 88usize;
    let past_eof = (trunc.len() as u64).saturating_add(0x10_0000);
    let past_eof_32 = 0x7fff_0000u32;
    for k in 6..12 {
        let base = idx_addr + k * entry_size;
        trunc[base..base + 4].copy_from_slice(&past_eof_32.to_le_bytes());
        trunc[base + 72..base + 80].copy_from_slice(&past_eof.to_le_bytes());
    }

    let raw = RawFileReader::open(std::io::Cursor::new(&trunc)).unwrap();
    assert_eq!(raw.declared_scans, 12);
    assert_eq!(raw.num_scans, 5);
    assert_eq!(raw.scan_index.len(), 5);
    assert_eq!(raw.scan_events.len(), 12);
    assert!(!raw.events_by_class());
    assert!(raw.warnings.iter().any(|w| matches!(
        w,
        opentfraw::Warning::Truncated {
            scans_declared: 12,
            scans_readable: 5,
            ..
        }
    )));

    let mut orig = mzlab_lettori::open(set(intact), &Limits::sito()).unwrap();
    let orig_idx = orig.index(0).unwrap().to_vec();

    let mut native = mzlab_lettori::open(set(trunc.clone()), &Limits::sito()).unwrap();
    let mut bare = mzlab_lettori::open_bare(set(trunc.clone()), &Limits::sito()).unwrap();
    let mut sess = Sessions::default();
    let h = sess.insert(mzlab_lettori::open_bare(set(trunc), &Limits::sito()).unwrap());
    let mut ext = ExternalReader::new(ViaSession { s: sess, h }).unwrap();

    for (label, r) in [
        ("native", native.as_mut()),
        ("bare", bare.as_mut()),
        ("external", &mut ext as &mut dyn Reader),
    ] {
        let ix = r.index(0).unwrap().to_vec();
        assert_eq!(ix.len(), 5, "{label}: kept scan count");
        for k in 0..5 {
            assert_eq!(ix[k].livello, orig_idx[k].livello, "{label} scan {k} level");
            assert_eq!(
                ix[k].polarita, orig_idx[k].polarita,
                "{label} scan {k} polarity"
            );
            assert_eq!(ix[k].filtro, orig_idx[k].filtro, "{label} scan {k} filter");
            assert!(
                ix[k].filtro.starts_with("FTMS"),
                "{label} scan {k}: {}",
                ix[k].filtro
            );
            assert_eq!(
                ix[k].precursore, orig_idx[k].precursore,
                "{label} scan {k} precursor"
            );

            let s = r.scan(0, k).unwrap();
            assert_eq!(
                s.level, orig_idx[k].livello,
                "{label} decoded scan {k} level"
            );
            assert_eq!(
                s.filter, orig_idx[k].filtro,
                "{label} decoded scan {k} filter"
            );
            assert_eq!(
                s.precursor, orig_idx[k].precursore,
                "{label} decoded scan {k} precursor"
            );
            assert_eq!(
                s.polarity, orig_idx[k].polarita,
                "{label} decoded scan {k} polarity"
            );
        }
    }
}
