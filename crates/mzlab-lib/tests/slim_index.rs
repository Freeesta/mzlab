//! Slim files: a library written without its Flash index opens and reads, refuses to search, and `complete_index` turns it into exactly the file a
//! full build gives (same bytes), so the site can ship the small file and rebuild the index after the download.
mod common;
use common::*;
use mzlab_lib::build::{build_in_memory, complete_index, BuildOpts};
use mzlab_lib::read::{Library, CACHE_BYTES};
use mzlab_lib::search::{flash_scores, FlashMode, Query};

fn opts(slim: bool) -> BuildOpts {
    BuildOpts {
        slim,
        ..BuildOpts::default()
    }
}

fn pair() -> (Vec<u8>, Vec<u8>) {
    // 900 spectra of 24 peaks: more than three index pages per index
    let set = synth_set(11, 900, 24);
    let (full, _) = build_in_memory(&set, opts(false)).unwrap();
    let (slim, _) = build_in_memory(&set, opts(true)).unwrap();
    (full, slim)
}

fn complete(slim: &[u8]) -> Vec<u8> {
    let mut out = slim.to_vec();
    let lib = Library::open(slim, CACHE_BYTES).unwrap();
    let c = complete_index(&lib, &mut out, Vec::<u8>::new()).unwrap();
    assert!(c.added);
    assert_eq!(c.bytes, out.len() as u64);
    out
}

#[test]
fn slim_then_complete_equals_full_build() {
    let (full, slim) = pair();
    assert!(
        slim.len() * 2 < full.len(),
        "{} vs {}",
        slim.len(),
        full.len()
    );
    assert_eq!(complete(&slim), full);
}

#[test]
fn a_slim_file_reads_but_does_not_search() {
    let (_, slim) = pair();
    let lib = Library::open(slim.as_slice(), CACHE_BYTES).unwrap();
    assert!(!lib.is_indexed());
    lib.verify().unwrap();
    let (mz, it) = lib.peaks(5).unwrap();
    assert!(!mz.is_empty() && mz.len() == it.len());
    lib.meta(5).unwrap();
    let q = Query::new(lib.rec(5).unwrap().prec, 1, &mz, &it).unwrap();
    let all: Vec<_> = std::iter::once(0..lib.n_spectra()).collect();
    let e = flash_scores(&lib, &q, FlashMode::Open, 0.02, &all).unwrap_err();
    assert_eq!(e.key, "lib.err.noIndex");
}

#[test]
fn the_completed_file_answers_like_the_full_one() {
    let (full, slim) = pair();
    let done = complete(&slim);
    let (a, b) = (
        Library::open(full.as_slice(), CACHE_BYTES).unwrap(),
        Library::open(done.as_slice(), CACHE_BYTES).unwrap(),
    );
    assert!(b.is_indexed());
    b.verify().unwrap();
    assert_eq!(a.fingerprint(), b.fingerprint());
    let all: Vec<_> = std::iter::once(0..a.n_spectra()).collect();
    for i in (0..a.n_spectra()).step_by(37) {
        let (mz, it) = a.peaks(i).unwrap();
        let q = Query::new(a.rec(i).unwrap().prec, 1, &mz, &it).unwrap();
        for m in [FlashMode::Open, FlashMode::NeutralLoss, FlashMode::Hybrid] {
            let (x, y) = (
                flash_scores(&a, &q, m, 0.02, &all).unwrap(),
                flash_scores(&b, &q, m, 0.02, &all).unwrap(),
            );
            assert!(!x.is_empty() && x.len() == y.len());
            for (p, r) in x.iter().zip(&y) {
                assert_eq!(p.index, r.index);
                assert_eq!(p.score.to_bits(), r.score.to_bits());
            }
        }
    }
}

#[test]
fn completing_twice_or_after_a_stop_gives_the_same_file() {
    let (full, slim) = pair();
    let done = complete(&slim);
    // a complete file is left alone
    let mut again = done.clone();
    let lib = Library::open(done.as_slice(), CACHE_BYTES).unwrap();
    let c = complete_index(&lib, &mut again, Vec::<u8>::new()).unwrap();
    assert!(!c.added);
    assert_eq!(again, full);
    // a stop after the sections and before the head: the file is still the slim one (plus bytes nobody points to) and completes again
    let mut stopped = full.clone();
    stopped[..512].copy_from_slice(&slim[..512]);
    let lib = Library::open(stopped.as_slice(), CACHE_BYTES).unwrap();
    assert!(!lib.is_indexed());
    let mut out = stopped.clone();
    complete_index(&lib, &mut out, Vec::<u8>::new()).unwrap();
    assert_eq!(out, full);
}

#[test]
fn a_damaged_peak_stops_the_completion() {
    let (_, slim) = pair();
    let lib = Library::open(slim.as_slice(), CACHE_BYTES).unwrap();
    let mut out = slim.clone();
    // a table scale that does not match the peaks (the table is not checksummed per record): the completion refuses
    let sec = lib
        .sections()
        .iter()
        .find(|s| s.kind == mzlab_lib::format::SEC_SPECTRA)
        .unwrap();
    let mut bad = slim.clone();
    let at = (sec.offset + sec.dir_len as u64 + 24) as usize;
    bad[at] ^= 0xff;
    let lib = Library::open(bad.as_slice(), CACHE_BYTES);
    // either the chunk CRC catches it on open/read or the scale check does; never a silent index
    let r = lib.and_then(|l| complete_index(&l, &mut out, Vec::<u8>::new()).map(|_| ()));
    assert!(r.is_err());
    assert_eq!(out, slim);
}

/// `libmatch_req::match_files` (the CLI `spectrum match` and the app op `libmatch`) answers the same text for a slim file as for the complete one:
/// the file is completed in a copy of its own that is removed afterwards, the file itself is never changed.
#[test]
fn match_files_completes_a_slim_file_in_a_copy() {
    use mzlab_lib::libmatch_req::match_files;
    let (full, slim) = pair();
    let dir = std::env::temp_dir().join(format!("mzlab-slim-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (f, s) = (dir.join("a.mzlib"), dir.join("b.mzlib"));
    std::fs::write(&f, &full).unwrap();
    std::fs::write(&s, &slim).unwrap();
    let lib = Library::open(full.as_slice(), CACHE_BYTES).unwrap();
    let (mz, it) = lib.peaks(40).unwrap();
    // the file is ordered by polarity then precursor: take the polarity of the record itself
    let rec = lib.rec(40).unwrap();
    let request = |name: &str| {
        serde_json::json!({"prec": rec.prec, "pol": rec.pol, "mz": mz, "it": it, "tol": 10,
            "tol_unit": "ppm", "frag_da": 0.01, "top": 5, "names": [name]})
        .to_string()
    };
    let (a, b) = (
        match_files(std::slice::from_ref(&f), &request("x")).unwrap(),
        match_files(std::slice::from_ref(&s), &request("x")).unwrap(),
    );
    assert_eq!(a, b);
    assert!(
        !a.contains("\"compounds\":[]"),
        "the query finds its own spectrum: {a}"
    );
    assert_eq!(
        std::fs::read(&s).unwrap(),
        slim,
        "the slim file is left as it was"
    );
    let left: Vec<_> = std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(&format!("mzlab-slim-{}", std::process::id()))
        })
        .collect();
    assert!(left.is_empty(), "{left:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}
