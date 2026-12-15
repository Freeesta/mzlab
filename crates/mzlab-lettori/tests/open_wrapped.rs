//! An mzML inside `.bz2`, a one-entry `.zip`, a double `.gz` and a mix gives the scans of the plain file (MZML-WRAPPED, app and CLI).
#![cfg(feature = "wrapped")]

mod common;

use common::*;
use flate2::write::GzEncoder;
use flate2::Compression;
use mzlab_core::readers::Limits;
use std::io::Write;

fn gz(b: &[u8]) -> Vec<u8> {
    let mut e = GzEncoder::new(Vec::new(), Compression::default());
    e.write_all(b).unwrap();
    e.finish().unwrap()
}

/// A zip with one stored entry (no compression: the test needs no deflate writer), the central directory written by hand.
fn zip(name: &str, data: &[u8]) -> Vec<u8> {
    let mut c = flate2::Crc::new();
    c.update(data);
    let crc = c.sum();
    let mut out = Vec::new();
    let le32 = |v: u32| v.to_le_bytes();
    let le16 = |v: u16| v.to_le_bytes();
    out.extend([0x50, 0x4b, 3, 4]);
    out.extend(le16(20));
    out.extend(le16(0));
    out.extend(le16(0));
    out.extend([0u8; 4]);
    out.extend(le32(crc));
    out.extend(le32(data.len() as u32));
    out.extend(le32(data.len() as u32));
    out.extend(le16(name.len() as u16));
    out.extend(le16(0));
    out.extend(name.as_bytes());
    out.extend(data);
    let cd = out.len() as u32;
    out.extend([0x50, 0x4b, 1, 2]);
    out.extend(le16(20));
    out.extend(le16(20));
    out.extend(le16(0));
    out.extend(le16(0));
    out.extend([0u8; 4]);
    out.extend(le32(crc));
    out.extend(le32(data.len() as u32));
    out.extend(le32(data.len() as u32));
    out.extend(le16(name.len() as u16));
    out.extend([0u8; 12]);
    out.extend(le32(0));
    out.extend(name.as_bytes());
    let size = out.len() as u32 - cd;
    out.extend([0x50, 0x4b, 5, 6]);
    out.extend([0u8; 4]);
    out.extend(le16(1));
    out.extend(le16(1));
    out.extend(le32(size));
    out.extend(le32(cd));
    out.extend(le16(0));
    out
}

/// `mzml_di(&scans(), Cod::Piano, None)` through the reference bzip2 (Python `bz2.compress`), kept as a file so the test needs no tool (the plain file is deterministic).
const BZ: &[u8] = include_bytes!("data/run.mzML.bz2");

fn counts(name: &str, bytes: Vec<u8>) -> Vec<(usize, Vec<f64>)> {
    let mut l = mzlab_lettori::open(file_set(name, bytes), &Limits::sito()).unwrap();
    let n = l.samples()[0].scansioni;
    (0..n).map(|k| (n, l.scan(0, k).unwrap().mz)).collect()
}

#[test]
fn every_wrapper_gives_the_scans_of_the_plain_file() {
    let plain = mzml_di(&scans(), Cod::Piano, None);
    // the plain file is the engine's own reader (the registry only takes the layouts the engine refuses)
    let want: Vec<(usize, Vec<f64>)> = {
        let r = mzlab_core::mzml::read(&plain[..]).unwrap();
        let n = r.spectra.len();
        r.spectra.iter().map(|s| (n, s.mz.clone())).collect()
    };
    assert!(!want.is_empty());
    for (name, b) in [
        ("run.mzML.bz2", BZ.to_vec()),
        ("run.mzML.gz.gz", gz(&gz(&plain))),
        ("run.mzML.zip", zip("run.mzML", &plain)),
        ("run.mzML.bz2.gz", gz(BZ)),
    ] {
        assert_eq!(counts(name, b), want, "{name}");
    }
}
