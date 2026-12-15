#![cfg(feature = "thermo")]
//! A Thermo `.raw` cut before its MS run header, with the UV run headers still readable, is a cut file (`err.file.rawTruncated`), not a
//! 0-MS file that converts to an mzML with no spectrum and exit 0 (`#4932`). Pure-Rust synthetic `.raw` only.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use std::io::Cursor;

use mzlab_core::readers::{FileSet, Limits, Member};
use opentfraw::RawFileReader;

mod common_thermo_multi_uv;
use common_thermo_multi_uv::{build_raw_ms_last, AnalogSpec};

fn uv() -> [AnalogSpec<'static>; 1] {
    [AnalogSpec {
        name: "UV_VIS_1",
        unit: "mAU",
        stride_16: true,
        points: &[(0.1, 10.0), (0.5, 42.0), (1.0, 15.0)],
    }]
}

fn set(b: Vec<u8>) -> FileSet {
    FileSet {
        members: vec![Member {
            name: "cut.raw".into(),
            dim: b.len() as u64,
            data: Box::new(b),
            sha1: None,
        }],
    }
}

#[test]
fn intact_file_with_uv_before_ms_opens_with_its_scans() {
    let (raw, _) = build_raw_ms_last(3, &uv());
    let r = RawFileReader::open(Cursor::new(&raw)).unwrap();
    assert_eq!(r.num_scans, 3);
}

#[test]
fn cut_before_the_ms_run_header_is_refused_as_truncated() {
    let (raw, ms_rh) = build_raw_ms_last(3, &uv());
    let cut = raw[..(ms_rh as usize + 8)].to_vec();
    match RawFileReader::open(Cursor::new(&cut)) {
        Err(opentfraw::Error::Truncated { stage, .. }) => assert_eq!(stage, "RunHeader"),
        other => panic!("expected a cut-file refusal, got {:?}", other.map(|_| ())),
    }
    assert!(mzlab_lettori::open(set(cut), &Limits::sito()).is_err());
}
