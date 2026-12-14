//! The provisional TIC of a native build (`early_then_open`): a `.raw` gives it from its scan head before its reader is opened, with the bits of the
//! index's TIC; a sample the head cannot serve gets it from the opened reader. Synthetic `.raw` of the readers tests (invented numbers).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::early_then_open;
use crate::idx_progress::Board;
use mzlab_core::readers::{tic_ms1, FileSet, Limits, Member};
use serde_json::Value;

#[path = "../../mzlab-lettori/tests/common/thermo.rs"]
mod thermo;

fn set(bytes: &[u8]) -> FileSet {
    FileSet {
        members: vec![Member {
            name: "s.raw".into(),
            dim: bytes.len() as u64,
            data: Box::new(bytes.to_vec()),
            sha1: None,
        }],
    }
}

/// The `tic` member of the board for `s.raw`, as the page reads it.
fn board_tic(b: &Board) -> Option<(Vec<f64>, Vec<f64>)> {
    let j: Value = serde_json::from_str(&b.json("s.raw")).unwrap();
    let list = |k: &str| -> Vec<f64> {
        j["tic"][k]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect()
    };
    j.get("tic").map(|_| (list("rt"), list("tic")))
}

#[test]
fn a_raw_shows_its_tic_from_the_head_before_its_reader_opens() {
    let bytes = thermo::Raw::tsq(63, 40).bytes();
    let b = Board::default();
    let e = b.begin("s.raw");
    let mut before = None;
    let mut l = early_then_open(&e.p, 0, set(&bytes), || {
        before = board_tic(&b);
        mzlab_lettori::open_sample(set(&bytes), &Limits::desktop(), None)
    })
    .unwrap();
    let (rt, tic) = tic_ms1(l.index(0).unwrap());
    let shown = before.expect("the TIC is on the board before the reader opens");
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!((bits(&shown.0), bits(&shown.1)), (bits(&rt), bits(&tic)));
}

#[test]
fn a_sample_the_head_cannot_serve_takes_the_tic_of_its_index() {
    let bytes = thermo::Raw::tsq(63, 40).bytes();
    let b = Board::default();
    let e = b.begin("s.raw");
    let mut before = Some((Vec::new(), Vec::new()));
    // sample 1 of the set: the head is read for sample 0 only, so the TIC comes after the reader opens
    let opened = early_then_open(&e.p, 1, set(&bytes), || {
        before = board_tic(&b);
        mzlab_lettori::open_sample(set(&bytes), &Limits::desktop(), None)
    });
    assert_eq!(before, None, "nothing shown before the reader");
    assert!(
        opened.is_err(),
        "a .raw has one sample: its index refuses sample 1"
    );
}
