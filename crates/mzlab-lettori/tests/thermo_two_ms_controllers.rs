#![cfg(feature = "thermo")]
//! A Thermo `.raw` with two MS controllers (`#5241`, `RAW-MULTI-MS-CONTROLLER`): the reader opens the first one, as before, and a warning says that
//! the second is left out, so its scans are not lost in silence. A file with one MS controller (with or without UV ones) gets no such warning.
//! Synthetic file (invented numbers), no lab data.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use std::io::Cursor;

use opentfraw::{RawFileReader, Warning};

mod common_thermo_multi_uv;
use common_thermo_multi_uv::{build_raw, build_raw_two_ms, AnalogSpec};

fn second_ms_warning(w: &Warning) -> bool {
    matches!(w, Warning::Skipped { stage: "RunHeader", detail, .. } if detail.contains("second MS controller"))
}

#[test]
fn the_second_ms_controller_is_reported_and_the_first_is_read() {
    let raw = build_raw_two_ms(3, 5);
    let r = RawFileReader::open(Cursor::new(&raw)).unwrap();
    assert_eq!(r.num_scans, 3, "the first MS controller is the one read");
    let n = r.warnings.iter().filter(|w| second_ms_warning(w)).count();
    assert_eq!(
        n, 1,
        "one warning for the second controller: {:?}",
        r.warnings
    );
    let text = r
        .warnings
        .iter()
        .find(|w| second_ms_warning(w))
        .unwrap()
        .text();
    assert!(
        text.contains("only the first MS controller is read"),
        "{text}"
    );
}

#[test]
fn one_ms_controller_with_a_uv_one_has_no_such_warning() {
    let uv = AnalogSpec {
        name: "UV_VIS_1",
        unit: "mAU",
        stride_16: true,
        points: &[(0.1, 10.0), (0.5, 42.0)],
    };
    let raw = build_raw(3, &[uv], false);
    let r = RawFileReader::open(Cursor::new(&raw)).unwrap();
    assert_eq!(r.num_scans, 3);
    assert!(
        !r.warnings.iter().any(second_ms_warning),
        "{:?}",
        r.warnings
    );
}
