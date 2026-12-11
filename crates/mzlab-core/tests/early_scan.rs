//! A scan read before the index (`early_scan::bytes`) carries the points the index of the same file gives for it (`source::ReaderSource` on the row
//! of `mzidx_reader::righe`) and the fields of its row of `Reader::index`; `early_scan::nearest` picks the scan of the provisional TIC. On the made-up
//! reader (empty scans, 64-bit intensities, arrays of unequal length) and on the Thermo `.raw` files of the data repository (skipped without `MZLAB_DATI`).
#![allow(clippy::indexing_slicing)]
#![allow(clippy::disallowed_methods)]

mod fake_reader;

use fake_reader::Finto;
use mzlab_core::idxread::Scan;
use mzlab_core::readers::{self, FileSet, Limits, Member, Reader};
use mzlab_core::source::{ReaderSource, Scansioni};
use mzlab_core::{early_scan, mzidx_reader};

#[path = "../../../tools/dati_percorsi.rs"]
mod dati_percorsi;

fn doubles(b: &[u8]) -> Vec<f64> {
    b.chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

/// Every scan of sample 0 (or one in `step`): the early bytes against the index's own reading of the scan.
fn same_as_the_index(label: &str, l: &mut dyn Reader, step: usize) {
    let rows = mzidx_reader::righe(l, 0).unwrap().rows.len();
    let entries = l.index(0).unwrap().to_vec();
    assert_eq!(rows, entries.len(), "{label}");
    for k in (0..entries.len()).step_by(step.max(1)) {
        let b = early_scan::bytes(l, 0, k).unwrap();
        let hl = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let head: serde_json::Value = serde_json::from_slice(&b[4..4 + hl]).unwrap();
        let n = head["n"].as_u64().unwrap() as usize;
        assert_eq!(b.len(), 4 + hl + 16 * n, "{label} scan {k}");
        let v = doubles(&b[4 + hl..]);
        let row = Scan {
            k: Some(k),
            ..Scan::default()
        };
        let (mz, y) = ReaderSource { l: &mut *l, c: 0 }.spettro(&row).unwrap();
        assert_eq!(n, mz.len(), "{label} scan {k}");
        let bits = |a: &[f64]| a.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&v[..n]), bits(&mz), "{label} scan {k}: m/z");
        assert_eq!(bits(&v[n..]), bits(&y), "{label} scan {k}: intensity");
        let e = &entries[k];
        assert_eq!(head["schema"], "early_scan/1");
        assert_eq!(head["k"].as_u64(), Some(k as u64));
        assert_eq!(head["scans"].as_u64(), Some(entries.len() as u64));
        assert_eq!(head["rt"].as_f64().map(f64::to_bits), Some(e.rt.to_bits()));
        assert_eq!(head["level"].as_u64(), Some(u64::from(e.livello)));
        assert_eq!(head["polarity"].as_i64(), Some(i64::from(e.polarita)));
        assert_eq!(head["filter"].as_str(), Some(e.filtro.as_str()));
        assert_eq!(head["id"].as_str(), Some(e.id.as_str()));
    }
    assert_eq!(
        early_scan::bytes(l, 0, entries.len()).unwrap_err().key,
        "err.scan.outside"
    );
}

#[test]
fn made_up_scans() {
    for (n, peaks, seed) in [(0, 10, 1), (1, 10, 2), (60, 40, 4), (1200, 30, 6)] {
        same_as_the_index(&format!("vario{n}"), &mut Finto::vario(n, peaks, seed), 1);
        let unequal = Finto::vario(n, peaks, seed).with_different_lengths();
        same_as_the_index(&format!("unequal{n}"), &mut { unequal }, 1);
    }
}

/// The scan of a click is one of the scans the provisional TIC draws, the nearest in time; the earlier one of a tie.
#[test]
fn the_nearest_scan_is_one_of_the_tic() {
    let mut l = Finto::vario(400, 5, 3);
    let entries = l.index(0).unwrap().to_vec();
    let (rt, _) = readers::tic_ms1(&entries);
    assert!(rt.len() > 2);
    let ms1 = entries.iter().any(|e| e.livello == 1);
    for (i, t) in rt.iter().enumerate() {
        let k = early_scan::nearest(&entries, *t).unwrap();
        assert_eq!(entries[k].rt.to_bits(), t.to_bits(), "point {i}");
        assert!(!ms1 || entries[k].livello == 1);
    }
    let first = early_scan::nearest(&entries, f64::NEG_INFINITY).unwrap();
    assert_eq!(entries[first].rt.to_bits(), rt[0].to_bits());
    let last = early_scan::nearest(&entries, f64::INFINITY).unwrap();
    assert_eq!(entries[last].rt.to_bits(), rt[rt.len() - 1].to_bits());
    assert_eq!(early_scan::nearest(&entries, f64::NAN), None);
    assert_eq!(early_scan::nearest(&[], 1.0), None);
}

#[test]
fn thermo_files_of_the_data_repository() {
    let Some(rd) =
        dati_percorsi::path("dati/formati/thermo/raw").and_then(|d| std::fs::read_dir(d).ok())
    else {
        eprintln!("skipped: no data repository");
        return;
    };
    let mut seen = 0;
    for f in rd.flatten() {
        let path = f.path();
        if path.extension().and_then(|e| e.to_str()) != Some("raw") {
            continue;
        }
        let file = std::fs::File::open(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let fs = FileSet {
            members: vec![Member {
                name: name.clone(),
                dim: file.metadata().unwrap().len(),
                data: Box::new(file),
                sha1: None,
            }],
        };
        let Ok(mut l) = readers::open(fs, &Limits::desktop()) else {
            continue;
        };
        let n = l.index(0).map_or(0, |v| v.len());
        same_as_the_index(&name, &mut *l, n / 150 + 1);
        seen += 1;
    }
    eprintln!("{seen} .raw files compared");
}
