//! `parentms2::check`: the scan by number (the `scan=N` of the id, else the position + 1, as `spectrum get --scan`), the SHA-256 of the whole file
//! read in blocks, the most intense peaks first, the warnings (MS1 scan, another file than the card's) and the keyed error of a missing scan.

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::parentms2::check;

fn file(ids: &[&str]) -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "r".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(ids.len()).unwrap();
    for (i, id) in ids.iter().enumerate() {
        w.spectrum(&Spectrum {
            index: i,
            id: id.to_string(),
            level: if i == 0 { 1 } else { 2 },
            rt: 1.0 + i as f64,
            polarity: -1,
            precursor: (i > 0).then_some(250.0),
            mz: vec![50.0, 70.0, 90.0],
            intensity: vec![10.0, 30.0, 30.0],
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

#[test]
fn the_scan_is_found_by_number_and_the_file_is_hashed_whole() {
    let b = file(&["scan=101", "scan=102", "scan=103"]);
    let sha = mzlab_core::budget::sha256_hex(&b);
    let v: serde_json::Value =
        serde_json::from_str(&check(&b[..], "f.mzML", 102, Some(&sha.to_uppercase())).unwrap())
            .unwrap();
    assert_eq!(v["sha256"], sha.as_str());
    assert_eq!(v["bytes"], b.len());
    assert_eq!(
        (v["same_file"].as_bool(), v["spectra"].as_i64()),
        (Some(true), Some(3))
    );
    let s = &v["spectrum"];
    assert_eq!(
        (
            s["index"].as_i64(),
            s["ms_level"].as_i64(),
            s["polarity"].as_str()
        ),
        (Some(1), Some(2), Some("negative"))
    );
    // equal intensities keep the m/z order
    assert_eq!(s["top"], serde_json::json!([[70, 30], [90, 30], [50, 10]]));
    assert_eq!(v["warnings"], serde_json::json!([]));
}

#[test]
fn an_ms1_scan_and_another_file_are_warnings_and_a_missing_scan_is_an_error() {
    let b = file(&["index=0", "index=1"]);
    // no scan= in the ids: the number is the position + 1
    let v: serde_json::Value =
        serde_json::from_str(&check(&b[..], "f.mzML", 1, Some("ab")).unwrap()).unwrap();
    let keys: Vec<&str> = v["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["level", "sha256"]);
    assert_eq!(v["same_file"].as_bool(), Some(false));
    let e = check(&b[..], "f.mzML", 5, None).unwrap_err();
    assert_eq!(e.key, "err.parent.scan");
    let p: Vec<(String, String)> = e
        .params
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    assert!(
        p.contains(&("first".into(), "1".into())) && p.contains(&("last".into(), "2".into())),
        "{p:?}"
    );
}

#[test]
fn a_file_that_is_not_mzml_is_the_readers_error() {
    assert!(check(
        &b"stand-in for a reference MS2 file\n"[..],
        "f.mzML",
        1,
        None
    )
    .is_err());
}
