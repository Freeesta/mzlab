//! `trace xic --rt-ref` on synthetic centroid files whose whole run is late by a known time: the reference ion gives the shift, the trace of another
//! ion lands at the same RT as in the file on time, a second tall peak or a narrow search moves nothing and says why, and the flag is opt-in.

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter, Options};

use crate::{execute, Outcome};

const SCANS: usize = 80;
/// The reference ion and the ion traced, with the scan of their apex in a file on time.
const REF: (f64, usize) = (300.0, 40);
const ION: (f64, usize) = (200.0, 25);

/// One file late by `late` minutes; `rival` adds a second reference peak of 0.8 of its height 12 scans later.
fn mzml(late: f64, rival: bool) -> Vec<u8> {
    let head = Header {
        run: "s".into(),
        ..Default::default()
    };
    let mut w = MzmlWriter::with_options(Vec::new(), &head, Options::default()).unwrap();
    w.open_spectra(SCANS).unwrap();
    let g = |i: usize, apex: usize| {
        let x = (i as f64 - apex as f64) / 2.0;
        (-0.5 * x * x).exp()
    };
    for i in 0..SCANS {
        let mut r = 2e5 * g(i, REF.1) + 30.0;
        if rival {
            r += 1.6e5 * g(i, REF.1 + 12);
        }
        let y = vec![(1e5 * g(i, ION.1) + 30.0) as f32, r as f32];
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: late + 0.5 + 0.02 * i as f64,
            polarity: 1,
            profile: false,
            filter: "+ c ESI Q1MS [100.000-400.000]".into(),
            precursor: None,
            mz: vec![ION.0, REF.0],
            intensity: y,
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

fn file(tag: &str, late: f64, rival: bool) -> String {
    let dir = std::env::temp_dir().join(format!("mzlab_rtref_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("s.mzML");
    std::fs::write(&p, mzml(late, rival)).unwrap();
    p.to_string_lossy().into_owned()
}

fn xic(f: &str, extra: &[&str]) -> Outcome {
    let mut a: Vec<String> = ["trace", "xic", f, "--mz", "200", "--da", "0.3"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    a.extend(extra.iter().map(|s| s.to_string()));
    execute(&a)
}

/// The RT of the tallest point of a `trace/1` document.
fn apex(doc: &str) -> f64 {
    let v: serde_json::Value = serde_json::from_str(doc).unwrap();
    let pts = v["points"].as_array().unwrap();
    let top = pts
        .iter()
        .max_by(|a, b| a[1].as_f64().unwrap().total_cmp(&b[1].as_f64().unwrap()))
        .unwrap();
    top[0].as_f64().unwrap()
}

fn text(o: &Outcome) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn a_late_run_is_written_in_the_frame_of_its_reference() {
    let expected = 0.5 + 0.02 * REF.1 as f64;
    let spec = format!("300@{expected}");
    let on_time = xic(&file("ontime", 0.0, false), &["--rt-ref", &spec]);
    let late = xic(&file("late", 0.14, false), &["--rt-ref", &spec]);
    let plain = xic(&file("late", 0.14, false), &[]);
    assert_eq!((on_time.code, late.code, plain.code), (0, 0, 0));
    let doc = text(&late);
    let v: serde_json::Value = serde_json::from_str(&doc).unwrap();
    let ev = &v["evidence"];
    assert_eq!(ev["rt_shift_min"], 0.14);
    assert_eq!(ev["rt_ref"]["status"], "ok");
    assert_eq!(ev["rt_ref"]["expected_rt"], expected);
    assert_eq!(ev["rt_ref"]["peaks_in_search"], 1);
    assert!(late.stderr.contains("rt reference s.mzML: +0.14 min"));
    // the traced ion peaks where it peaks in the file on time; without the flag it stays late and no byte of the reference is written
    assert!((apex(&doc) - apex(&text(&on_time))).abs() < 1e-9);
    assert!((apex(&text(&plain)) - apex(&doc) - 0.14).abs() < 1e-9);
    assert!(!text(&plain).contains("rt_ref") && !plain.stderr.contains("rt reference"));
}

#[test]
fn a_rival_peak_or_a_narrow_search_moves_nothing_and_says_why() {
    let f = file("rival", 0.1, true);
    let o = xic(&f, &["--rt-ref", "300@1.3:0.5"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_str(&text(&o)).unwrap();
    let r = &v["evidence"]["rt_ref"];
    assert_eq!(
        (r["status"].as_str(), v["evidence"]["rt_shift_min"].as_f64()),
        (Some("ambiguous"), Some(0.0))
    );
    assert_eq!(r["runner_up"]["height_ratio"], 0.8);
    assert!(o.stderr.contains("(warn.rt.ref.ambiguous)"));
    let narrow = xic(&f, &["--rt-ref", "300@1.0:0.05"]);
    assert_eq!(narrow.code, 0);
    assert!(
        narrow.stderr.contains("(warn.rt.ref.notFound)"),
        "{}",
        narrow.stderr
    );
}

#[test]
fn a_bad_spec_is_exit_2_by_its_key_and_the_plan_names_the_reference() {
    let f = file("spec", 0.0, false);
    for (spec, key) in [
        ("300", "err.rt.ref.spec"),
        ("x@1", "err.rt.ref.spec"),
        ("300@-1", "err.rt.ref.spec"),
        ("300@1:9", "err.rt.ref.span"),
    ] {
        let o = xic(&f, &["--rt-ref", spec]);
        assert_eq!(o.code, 2, "{spec}");
        assert!(o.stderr.contains(key), "{spec}: {}", o.stderr);
    }
    let plan = text(&xic(&f, &["--rt-ref", "300@1.3", "--dry-run"]));
    assert!(
        plan.contains(",\"rt_ref\":{\"ion_mz\":300,\"expected_rt\":1.3,\"span_min\":0.6}"),
        "{plan}"
    );
}
