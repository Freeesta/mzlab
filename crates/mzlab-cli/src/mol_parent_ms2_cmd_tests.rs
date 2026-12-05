//! `mol parent-ms2`: the bytes of `mzlab_core::parentms2::check` on a synthetic MS2 file, the scan and SHA-256 taken from a card, and the exit codes.

use super::run;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

/// Three product-ion scans (`scan=11`, `12`, `13`) of a generic precursor, and one survey scan before them (`scan=10`).
pub(crate) fn synthetic_ms2() -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "ref_ms2".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(4).unwrap();
    for i in 0..4usize {
        let level = if i == 0 { 1 } else { 2 };
        let mz: Vec<f64> = (0..6).map(|k| 60.0 + 25.5 * k as f64 + i as f64).collect();
        w.spectrum(&Spectrum {
            index: i,
            id: format!("controllerType=0 controllerNumber=1 scan={}", 10 + i),
            level,
            rt: 3.0 + 0.01 * i as f64,
            polarity: 1,
            profile: false,
            filter: String::new(),
            precursor: (level == 2).then_some(230.1),
            intensity: (0..6)
                .map(|k| 1000.0 * ((k * 7 + i) % 6 + 1) as f32)
                .collect(),
            mz,
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_cli_gives_the_bytes_of_the_engine_and_takes_the_scan_from_the_card() {
    let dir = std::env::temp_dir().join(format!("parent_ms2_cli_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (file, card) = (dir.join("ref_ms2.mzML"), dir.join("card.json"));
    let bytes = synthetic_ms2();
    std::fs::write(&file, &bytes).unwrap();
    let want = mzlab_core::parentms2::check(&bytes[..], "ref_ms2.mzML", 12, None).unwrap();
    let o = run(args(&[file.to_str().unwrap(), "--scan", "12", "--json"]));
    assert_eq!(
        (o.code, String::from_utf8(o.stdout).unwrap()),
        (0, format!("{want}\n"))
    );
    let sha = mzlab_core::budget::sha256_hex(&bytes);
    std::fs::write(&card, format!("{{\"schema\":\"parent/1\",\"ms2\":{{\"file\":\"ref_ms2.mzML\",\"sha256\":\"{sha}\",\"scan\":12}}}}")).unwrap();
    let o = run(args(&[
        file.to_str().unwrap(),
        "--card",
        card.to_str().unwrap(),
        "--json",
    ]));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(
        (
            v["scan"].as_i64(),
            v["same_file"].as_bool(),
            v["spectrum"]["ms_level"].as_i64()
        ),
        (Some(12), Some(true), Some(2))
    );
    // a card's sample (made from a vendor file) on an mzML of one sample: read as it is, with a note, same bytes
    let card2 = dir.join("card_sample.json");
    std::fs::write(&card2, format!("{{\"schema\":\"parent/1\",\"ms2\":{{\"file\":\"ref_ms2.mzML\",\"sha256\":\"{sha}\",\"scan\":12,\"sample\":2}}}}")).unwrap();
    let c2 = card2.to_str().unwrap();
    let o2 = run(args(&[file.to_str().unwrap(), "--card", c2, "--json"]));
    assert_eq!((o2.code, &o2.stdout), (0, &o.stdout));
    assert!(
        o2.stderr.contains("the card names sample 2"),
        "{}",
        o2.stderr
    );
    std::fs::write(&card2, format!("{{\"schema\":\"parent/1\",\"ms2\":{{\"file\":\"x\",\"sha256\":\"{sha}\",\"scan\":12,\"sample\":-1}}}}")).unwrap();
    assert_eq!(run(args(&[file.to_str().unwrap(), "--card", c2])).code, 2);
    // a scan the file does not hold: the keyed error and exit 5, never a card
    let o = run(args(&[file.to_str().unwrap(), "--scan", "99"]));
    assert_eq!(
        (o.code, o.error.map(|e| e.key)),
        (5, Some("err.parent.scan".to_string()))
    );
    // the text form lists the most intense peak first; the survey scan is a warning, not a refusal
    let o = run(args(&[file.to_str().unwrap(), "--scan", "10"]));
    assert_eq!(o.code, 0);
    assert!(
        o.stderr.contains("warning: level = scan 10 is MS1"),
        "{}",
        o.stderr
    );
    for (a, code) in [
        (vec!["/no/such.mzML", "--scan", "1"], 4),
        (vec![file.to_str().unwrap()], 2),
        (vec![file.to_str().unwrap(), "--scan", "x"], 2),
        // --sample is for a vendor file; a missing vendor file is exit 4 as a missing mzML
        (
            vec![file.to_str().unwrap(), "--scan", "12", "--sample", "1"],
            2,
        ),
        (
            vec![file.to_str().unwrap(), "--scan", "12", "--sample", "x"],
            2,
        ),
        (vec!["/no/such.wiff", "--scan", "1"], 4),
    ] {
        assert_eq!(run(args(&a)).code, code, "{a:?}");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_command_is_found_by_its_task_words() {
    let o = crate::execute(&args(&[
        "commands",
        "--find",
        "check",
        "the",
        "reference",
        "ms2",
        "scan",
        "--json",
    ]));
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("mol parent-ms2"), "{text}");
}
