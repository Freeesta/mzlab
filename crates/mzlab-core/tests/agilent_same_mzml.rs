//! The mzML of a synthetic Agilent `.D` has the same SHA-256 in the engine's reader (this crate, no `estesi`) and in the one of the `agilent` readers
//! module (`mzlab-lettori`, `estesi`, which includes this file): the first step to take the reader out of the engine .wasm (#5528). No laboratory data.

#![allow(clippy::disallowed_methods)]

use mzlab_core::budget::sha256_hex;
use mzlab_core::readers::FileSet;

mod agilent_synth;
mod conv_help;
use agilent_synth::*;

/// Hash of the mzML of `agilent_synth::sample()` written with `keep_flags`; both builds must give exactly this.
const SAME: &str = "f69f2ec952b016a36b28e47baac44a1ed74ed50ab6b25f483354b380b7f8fdf5";

#[test]
fn synthetic_d_gives_the_same_mzml_in_both_builds() {
    let (idx, peak) = encode(&sample());
    let out = conv_help::mzml(FileSet {
        members: vec![
            conv_help::member("x.D/AcqData/MSScan.bin", &idx),
            conv_help::member("x.D/AcqData/MSPeak.bin", &peak),
        ],
    });
    // the text is in the message so that a different machine can be compared line by line
    assert!(
        sha256_hex(&out) == SAME,
        "mzML changed ({}):\n{}",
        sha256_hex(&out),
        String::from_utf8_lossy(&out).replace('>', ">\n")
    );
}
