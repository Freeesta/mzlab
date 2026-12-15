//! A synthetic file cut short at every length gives one keyed error, or the scans it holds whole with the lost ones counted by `missing`: never fewer
//! scans, or a scan read short, unsaid. One base per reader that holds its file in one container (Shimadzu `.qgd` and `.lcd`).
#![cfg(feature = "shimadzu")]

mod common;

use mzlab_core::mzml::Spectrum;
use mzlab_core::readers::{FileSet, Limits, Member};

fn fs(name: &str, b: &[u8]) -> FileSet {
    FileSet {
        members: vec![Member {
            name: name.into(),
            dim: b.len() as u64,
            data: Box::new(b.to_vec()),
            sha1: None,
        }],
    }
}

/// The scans of the first sample and its missing count, or the key of the first error.
fn read(name: &str, b: &[u8]) -> Result<(Vec<Spectrum>, usize), &'static str> {
    let mut l = mzlab_lettori::open(fs(name, b), &Limits::sito()).map_err(|e| e.key)?;
    if l.samples().is_empty() {
        return Ok((Vec::new(), 0));
    }
    let n = l.index(0).map_err(|e| e.key)?.len();
    let scans = (0..n)
        .map(|k| l.scan(0, k))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.key)?;
    Ok((scans, l.missing(0)))
}

fn every_cut_is_told(name: &str, file: &[u8]) {
    let (want, m) = read(name, file).unwrap();
    assert!(!want.is_empty() && m == 0, "{name}: the whole file");
    for cut in (0..file.len()).step_by(16) {
        match read(name, &file[..cut]) {
            Err(key) => assert!(key.starts_with("err."), "{name} cut at {cut}: {key}"),
            Ok((have, missing)) => {
                let whole = have.len() <= want.len()
                    && have
                        .iter()
                        .zip(&want)
                        .all(|(a, b)| a.id == b.id && a.mz == b.mz && a.intensity == b.intensity);
                assert!(
                    whole,
                    "{name} cut at {cut}: a scan read short or out of place"
                );
                assert!(
                    have.len() == want.len() || missing > 0,
                    "{name} cut at {cut}: {} of {} scans and no notice",
                    have.len(),
                    want.len()
                );
            }
        }
    }
}

#[test]
fn a_shimadzu_file_cut_short_is_told() {
    every_cut_is_told("x.qgd", &common::shimadzu::qgd(8));
    every_cut_is_told("x.lcd", &common::shimadzu::lcd2020(8));
}

/// A copy cut before its directory (the header points past the end, `Ole::header_cut`) gets the same `err.file.cutShort` notice as one cut after it.
#[test]
fn a_shimadzu_file_cut_before_its_directory_is_cut_short() {
    for (name, file) in [
        ("x.qgd", common::shimadzu::qgd(8)),
        ("x.lcd", common::shimadzu::lcd2020(8)),
    ] {
        let mut told = 0;
        for cut in (8..file.len()).step_by(16) {
            if mzlab_core::ole::Ole::header_cut(&file[..cut]).is_some() {
                assert_eq!(
                    read(name, &file[..cut]).err(),
                    Some("err.file.cutShort"),
                    "{name} cut at {cut}"
                );
                told += 1;
            }
        }
        assert!(told > 0, "{name}: no cut before the directory");
    }
}

/// A copy cut inside its raw data, whole in header, directory and FAT, opens with the records it holds and counts the rest as missing (`warn.file.truncated`).
#[test]
fn a_shimadzu_file_cut_in_its_data_opens_partly() {
    let (name, file) = ("x.qgd", common::shimadzu::qgd_with(8, true));
    let (whole, _) = read(name, &file).unwrap();
    let partly = (0..file.len())
        .step_by(16)
        .filter_map(|cut| read(name, &file[..cut]).ok())
        .filter(|(have, missing)| !have.is_empty() && have.len() < whole.len() && *missing > 0)
        .count();
    assert!(partly > 0, "{name}: no cut opened with part of its scans");
}

/// A copy cut after its records, in a stream that is no record (here the last one), still reads every scan and says that it lost a stream.
#[test]
fn a_shimadzu_file_that_lost_only_a_side_stream_says_so() {
    let file = common::shimadzu::qgd_with(8, false);
    let mut told = 0;
    for cut in (0..file.len()).step_by(16) {
        let Ok(mut l) = mzlab_lettori::open(fs("x.qgd", &file[..cut]), &Limits::sito()) else {
            continue;
        };
        let loss = l.losses(0).unwrap();
        if l.index(0).unwrap().len() == 13 && loss.partial() {
            assert_eq!(loss.unit, "streams", "cut at {cut}");
            assert_eq!(loss.cause, "warn.file.truncated");
            told += 1;
        }
    }
    assert!(told > 0, "no cut lost only a side stream");
}

/// A copy that lost only `Spectrum Index` (written last) opens with every record it holds, found by walking the raw stream; the cut ones are counted. A scan never differs from the whole file's.
#[test]
fn a_shimadzu_file_that_lost_its_index_is_walked_from_its_records() {
    let file = common::shimadzu::qgd_index_last(8);
    let (whole, _) = read("x.qgd", &file).unwrap();
    let mut walked = 0;
    for cut in (0..file.len()).step_by(8) {
        let Ok((have, missing)) = read("x.qgd", &file[..cut]) else {
            continue;
        };
        assert!(
            have.iter()
                .zip(&whole)
                .all(|(a, b)| a.id == b.id && a.mz == b.mz && a.intensity == b.intensity),
            "cut at {cut}: a scan differs"
        );
        if have.len() == whole.len() && cut < file.len() {
            walked += 1;
            assert_eq!(missing, 0, "cut at {cut}");
        }
    }
    assert!(walked > 0, "no cut opened with every record and no index");
}
