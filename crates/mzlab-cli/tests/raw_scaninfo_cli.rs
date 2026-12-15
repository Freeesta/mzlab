//! `mzlab-cli spectrum header FILE (--scan NO | --rt MIN)` (`scaninfo/1`, `#4932`):
//! reads scan header metadata through `Reader::scan_header` on vendor files (and header XML on mzML) without decoding peaks,
//! matches `Routes::scaninfo` pairs, validates against `scaninfo/1`, and handles exit codes 2, 4, and 5.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use std::path::Path;
use std::process::{Command, Output};

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

#[path = "../../mzlab-lettori/tests/common/thermo.rs"]
mod thermo;

fn cli(args: &[&str], at: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mzlab-cli"))
        .args(args)
        .current_dir(at)
        .output()
        .unwrap()
}

fn json_out(o: &Output) -> serde_json::Value {
    serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stdout)))
}

#[test]
fn cli_spectrum_header_outputs_scaninfo_for_raw_and_mzml() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();

    let raw = d.join("tsq.raw");
    std::fs::write(&raw, thermo::Raw::tsq(63, 4).bytes()).unwrap();
    let o = cli(
        &[
            "spectrum",
            "header",
            raw.to_str().unwrap(),
            "--scan",
            "2",
            "--json",
        ],
        d,
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let doc = json_out(&o);
    assert_eq!(doc["schema"], "scaninfo/1");
    assert_eq!(doc["sid"], 1);
    assert_eq!(doc["no"], 2);
    assert!(
        doc["pairs"].as_array().is_some_and(|p| !p.is_empty()),
        "{doc}"
    );

    // mzML path with --rt lookup
    let mzml_path = d.join("run.mzML");
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "h".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(2).unwrap();
    for k in 0..2 {
        w.spectrum(&Spectrum {
            index: k,
            id: format!("scan={}", k + 1),
            level: 1,
            rt: 0.25 + 0.5 * k as f64,
            polarity: 1,
            filter: "+ c ESI Q1MS [100.000-400.000]".into(),
            mz: vec![150.0, 250.0],
            intensity: vec![500.0, 800.0],
            ..Spectrum::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    std::fs::write(&mzml_path, w.finish().unwrap()).unwrap();

    let o_mz = cli(
        &[
            "spectrum",
            "header",
            mzml_path.to_str().unwrap(),
            "--rt",
            "0.7",
            "--json",
        ],
        d,
    );
    assert_eq!(
        o_mz.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o_mz.stderr)
    );
    let dm = json_out(&o_mz);
    assert_eq!(dm["schema"], "scaninfo/1");
    assert_eq!(dm["sid"], 1);
    assert_eq!(dm["no"], 2);
    assert!(
        dm["pairs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == "filter string"),
        "{dm}"
    );

    // Usage / error contracts: missing selector (2), RT range (2), unknown scan (5), missing file (4)
    assert_eq!(
        cli(&["spectrum", "header", mzml_path.to_str().unwrap()], d)
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        cli(
            &[
                "spectrum",
                "header",
                mzml_path.to_str().unwrap(),
                "--rt",
                "0.1,0.5"
            ],
            d
        )
        .status
        .code(),
        Some(2)
    );
    assert_eq!(
        cli(
            &[
                "spectrum",
                "header",
                mzml_path.to_str().unwrap(),
                "--scan",
                "99"
            ],
            d
        )
        .status
        .code(),
        Some(5)
    );
    assert_eq!(
        cli(
            &[
                "spectrum",
                "header",
                d.join("nope.mzML").to_str().unwrap(),
                "--scan",
                "1"
            ],
            d
        )
        .status
        .code(),
        Some(4)
    );
}
