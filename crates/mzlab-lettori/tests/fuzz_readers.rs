//! The entry points of the fuzz targets of the readers modules (`fuzz/ingressi_lettori.rs`) in the ordinary tests: every family's entry returns on empty, short, pseudo-random and
//! truncated inputs (the coverage-guided search is `.github/workflows/fuzz.yml`).
#![cfg(feature = "tutte")]

mod common;
#[path = "../../../fuzz/ingressi_lettori.rs"]
#[allow(dead_code)]
mod ingressi_lettori;

use common::*;
use mzlab_core::numpress::Np;

fn random(n: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 24) as u8
        })
        .collect()
}

/// A fuzz entry: its name and the function it runs on the bytes.
type Entry = (&'static str, fn(&[u8]));

fn entries() -> Vec<Entry> {
    vec![
        ("aperti", ingressi_lettori::lettori_aperti),
        ("andi", ingressi_lettori::lettori_andi),
        ("hdf5", ingressi_lettori::lettori_hdf5),
        ("thermo", ingressi_lettori::lettori_thermo),
        ("agilent", ingressi_lettori::lettori_agilent),
        ("sciex", ingressi_lettori::lettori_sciex),
        ("waters", ingressi_lettori::lettori_waters),
        ("shimadzu", ingressi_lettori::lettori_shimadzu),
        ("bruker", ingressi_lettori::lettori_bruker),
    ]
}

#[test]
fn every_target_returns_on_arbitrary_bytes() {
    for (name, f) in entries() {
        f(&[]);
        f(&[0]);
        for seed in 1..6 {
            for n in [3, 17, 4096] {
                f(&random(n, seed * 7919 + n as u64));
            }
        }
        // a header-like start: the readers get past `riconosci` and into their own parsing
        let mut head = b"<mzML><spectrum>".to_vec();
        head.extend(random(512, 99));
        f(&head);
        // the signature of an HDF5 file followed by noise: the superblock parser and what it points to
        let mut h5 = b"\x89HDF\r\n\x1a\n".to_vec();
        h5.extend(random(512, 7));
        f(&h5);
        eprintln!("fuzz entry {name}: ok");
    }
}

#[test]
fn a_real_numpress_mzml_and_its_truncations_return() {
    let scan = scans();
    let file = mzml_di(
        &scan,
        Cod::Np {
            intensities: Np::Slof,
            zlib: false,
        },
        None,
    );
    for quarters in 1..4 {
        ingressi_lettori::lettori_aperti(&file[..file.len() * quarters / 4]);
    }
    ingressi_lettori::lettori_aperti(&file);
}

// the stored crashes of the coverage-guided runs (`fuzz/regressioni/lettori_<family>/*`) return too
#[test]
fn saved_crashes_no_longer_crash() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/regressioni");
    for (name, f) in entries() {
        let Ok(dir) = std::fs::read_dir(root.join(format!("lettori_{name}"))) else {
            continue;
        };
        for e in dir.flatten() {
            if let Ok(b) = std::fs::read(e.path()) {
                f(&b);
            }
        }
    }
}
