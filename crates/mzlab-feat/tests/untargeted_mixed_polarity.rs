//! `run_file` on a file whose MS1 scans switch polarity: with no polarity chosen it stops and names both counts; with 1 or -1 it reads that group.
#![cfg(feature = "untargeted")]

#[path = "untargeted_common/synth.rs"]
mod synth;

use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::upload::prepare;
use mzlab_feat::untargeted::pipeline::{run_file, UntParams};

/// The synthetic run with every other scan negative.
fn switching(scans: usize) -> Vec<u8> {
    let text = String::from_utf8(synth::mzml(scans, 40)).unwrap();
    let mut out = String::new();
    for (k, part) in text.split("<spectrum ").enumerate() {
        out += if k == 0 { "" } else { "<spectrum " };
        if k % 2 == 0 && k > 0 {
            out += &part
                .replace("MS:1000130", "MS:1000129")
                .replace("positive scan", "negative scan");
        } else {
            out += part;
        }
    }
    let text = out.into_bytes();
    let mut src = text.clone();
    let p = prepare(&mut src, text.len() as u64, "x.mzML").unwrap();
    build_mzml_to_vec(&p.table, &text, 64 << 20).unwrap().0
}

#[test]
fn both_polarities_without_a_choice_is_an_error_with_the_counts() {
    let mut ix = synth::open(switching(200));
    let e = run_file(&mut ix, &UntParams::default())
        .unwrap_err()
        .to_json();
    assert!(e.contains("err.detect.mixedPolarity"), "{e}");
    assert!(
        e.contains("\"positive\":\"100\"") && e.contains("\"negative\":\"100\""),
        "{e}"
    );
    for pol in [1, -1] {
        let p = UntParams {
            polarity: Some(pol),
            ..UntParams::default()
        };
        assert!(run_file(&mut synth::open(switching(200)), &p).is_ok());
    }
}
