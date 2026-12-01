#![cfg(feature = "waters")]
//! A `_FUNCnnn.IDX` whose size fits both row variants (a multiple of 330 bytes) is read as the variant whose offsets fit the DAT; an unknown mark stays a
//! notice and never turns the whole function into 0 scans.
mod common_waters;
use common_waters::*;
use mzlab_core::readers::{Limits, Reader};

/// One row of variant B (30 bytes, offset as `u64` at byte 22) with the whole word at byte 4 given.
fn row_b(offset: u64, word: u32, tic: f32, rt_min: f32) -> Vec<u8> {
    let mut r = vec![0u8; 30];
    r[4..8].copy_from_slice(&word.to_le_bytes());
    r[8..12].copy_from_slice(&tic.to_le_bytes());
    r[12..16].copy_from_slice(&rt_min.to_le_bytes());
    r[22..30].copy_from_slice(&offset.to_le_bytes());
    r
}

/// Function 1 with `n` scans of three 8-byte records, the index in variant B when `b`, every row with the mark byte `mark`.
fn folder(n: usize, b: bool, mark: u8) -> Vec<(String, Vec<u8>)> {
    let (mut dat, mut idx) = (Vec::new(), Vec::new());
    for k in 0..n {
        let rt = 0.5 + 0.1 * k as f32;
        let word = (u32::from(mark) << 24) | 3;
        let off = dat.len();
        idx.extend(if b {
            row_b(off as u64, word, 6000.0, rt)
        } else {
            idx_row_word(off as u32, word, 6000.0, rt)
        });
        for (mz, i) in peaks(k as u32) {
            dat.extend(word_int(i).to_le_bytes());
            dat.extend(word_mz(mz).to_le_bytes());
        }
    }
    vec![
        (
            "_FUNCTNS.INF".into(),
            function_record(0x12, 0x25, 1.0, &[(100.0, 1000.0, 0.0)]),
        ),
        ("_FUNC001.DAT".into(), dat),
        ("_FUNC001.IDX".into(), idx),
        (
            "_HEADER.TXT".into(),
            b"$$ Acquired Name: AMBIG_001\r\n$$ Cal Function 1: 0,1,T1\r\n".to_vec(),
        ),
    ]
}

fn open(f: Vec<(String, Vec<u8>)>) -> Box<dyn Reader> {
    mzlab_lettori::open_bare(file_set(f), &Limits::sito()).unwrap_or_else(|e| panic!("{}", e.key))
}

fn scans(f: Vec<(String, Vec<u8>)>) -> usize {
    open(f).index(0).unwrap().len()
}

#[test]
fn an_unknown_mark_does_not_drop_the_function_when_the_size_fits_both_variants() {
    // 15 rows of 22 bytes = 330 bytes = 11 rows of 30 bytes
    let f = folder(15, false, 0x1C);
    assert_eq!(f[2].1.len(), 330);
    let mut l = open(f);
    assert_eq!(l.index(0).unwrap().len(), 15);
    let m = l.method(0).unwrap();
    assert!(
        m.contains("function 1: unknown calibration flag 0x1C in 15 scans"),
        "{m}"
    );
}

#[test]
fn an_unknown_mark_in_variant_b_rows_that_also_fit_as_variant_a() {
    let f = folder(11, true, 0x1C);
    assert_eq!(f[2].1.len(), 330);
    let mut l = open(f);
    assert_eq!(l.index(0).unwrap().len(), 11);
    assert!(l
        .method(0)
        .unwrap()
        .contains("unknown calibration flag 0x1C in 11 scans"));
}

#[test]
fn a_file_of_each_real_variant_still_reads_as_itself() {
    // 30 rows of 22 bytes and 22 rows of 30 bytes are both 660 bytes
    assert_eq!(scans(folder(30, false, 0x18)), 30);
    assert_eq!(scans(folder(22, true, 0x18)), 22);
    assert_eq!(scans(folder(15, false, 0x18)), 15);
    assert_eq!(scans(folder(11, true, 0x4C)), 11);
}

#[test]
fn a_cut_dat_keeps_the_rule_of_the_marks() {
    // no offsets fit the shortened DAT (40 bytes), so the known marks decide as before: variant A, whose first scan (24 bytes) is the one whole scan left
    let mut f = folder(15, false, 0x18);
    f[1].1.truncate(40);
    let mut l = open(f);
    assert_eq!(l.index(0).unwrap().len(), 1);
    assert_eq!(l.scan(0, 0).unwrap().mz.len(), 3);
}
