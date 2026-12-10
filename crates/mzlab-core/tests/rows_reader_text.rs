//! The scan table built straight from a reader (`mzidx_reader::righe`: the row from the scan, or from the header built as its text would be read,
//! with the extras `Reader::row_extra` gives) equals, row by row and bit for bit, the table read from the header text the writer writes for the
//! whole `scan_extra` of every scan (`mzidx_reader::rows_by_text`), and the table of the mzML the converter writes. On a made-up reader that carries
//! every optional field (precursor chains, injection time, cvParams, texts the writer escapes) and on the Thermo `.raw` files of the data
//! repository (skipped without `MZLAB_DATI`).
#![allow(clippy::indexing_slicing)]
#![allow(clippy::disallowed_methods)]

mod conv_help;
mod fake_reader;
mod mzidx_meta;
mod rows_equal;

use std::path::PathBuf;

use fake_reader::Finto;
use mzlab_core::readers::{self, FileSet, Limits, Member, Reader};
use mzlab_core::{mzidx_reader, scantable};
use rows_equal::compare;

#[path = "../../../tools/dati_percorsi.rs"]
mod dati_percorsi;

fn both(label: &str, l: &mut dyn Reader) {
    let direct = mzidx_reader::righe(l, 0).unwrap();
    let text = mzidx_reader::rows_by_text(l, 0).unwrap();
    compare(label, &direct, &text);
}

#[test]
fn made_up_scans_with_every_extra() {
    for (n, peaks, seed) in [
        (0, 10, 1),
        (1, 10, 2),
        (60, 40, 4),
        (1200, 30, 6),
        (5000, 4, 9),
    ] {
        both(&format!("vario{n}"), &mut Finto::vario(n, peaks, seed));
        let trailer = Finto::vario(n, peaks, seed).with_extras_in_the_trailer();
        both(&format!("trailer{n}"), &mut { trailer });
        let unequal = Finto::vario(n, peaks, seed).with_different_lengths();
        both(&format!("unequal{n}"), &mut { unequal });
    }
}

/// A reader that leaves out of `row_extra` the userParams no row reads (the `.raw` reader): the rows are those of the whole header.
#[test]
fn rows_without_the_unread_user_params() {
    for (n, peaks, seed) in [(60, 40, 4), (1200, 30, 6), (5000, 4, 9)] {
        let mut l = Finto::vario(n, peaks, seed)
            .with_extras_in_the_trailer()
            .with_lean_rows();
        assert!(l.cards.iter().any(|c| c
            .extra
            .params
            .iter()
            .any(|(k, _)| k != "opentfraw.resolution" && !k.starts_with("cv:"))));
        both(&format!("lean{n}"), &mut l);
    }
}

/// The `.raw` files of the data repository under 400 MB.
fn raws() -> Vec<PathBuf> {
    let mut v = Vec::new();
    for dir in [
        "dati/formati",
        "dati/formati/thermo/raw",
        "dati/HRMS/Profile raw",
    ] {
        let Some(rd) = dati_percorsi::path(dir).and_then(|d| std::fs::read_dir(d).ok()) else {
            continue;
        };
        v.extend(
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("raw")))
                .filter(|p| p.metadata().is_ok_and(|m| m.len() < 400_000_000)),
        );
    }
    v.sort();
    v
}

fn open(path: &PathBuf) -> Option<Box<dyn Reader>> {
    let members = vec![Member {
        name: "sample.raw".into(),
        dim: std::fs::metadata(path).ok()?.len(),
        data: Box::new(std::fs::File::open(path).ok()?),
        sha1: None,
    }];
    readers::open(FileSet { members }, &Limits::sito()).ok()
}

#[test]
fn thermo_files_of_the_data_repository() {
    let files = raws();
    if files.is_empty() {
        eprintln!("SKIP rows_reader_text: no .raw in MZLAB_DATI");
        return;
    }
    let mut compared = 0;
    for path in files {
        // a file the reader refuses has no table either way
        let Some(mut l) = open(&path) else { continue };
        let Ok(direct) = mzidx_reader::righe(&mut *l, 0) else {
            assert!(mzidx_reader::rows_by_text(&mut *l, 0).is_err(), "{path:?}");
            continue;
        };
        let label = format!("{path:?}");
        let text = mzidx_reader::rows_by_text(&mut *l, 0).unwrap();
        compare(&label, &direct, &text);
        if let Ok(mut mzml) = conv_help::keep_flags().write(&mut *l, 0, Vec::new(), &mut |_, _| {})
        {
            let size = mzml.len() as u64;
            let read = scantable::read(&mut mzml, size).unwrap();
            compare(&format!("{label}, mzML"), &direct, &read);
        }
        compared += 1;
    }
    assert!(compared > 0, "no .raw could be opened");
}
