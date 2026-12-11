//! `--mz-offset +:SPEC,-:SPEC` (one offset per polarity) of `trace xic` and `features` on synthetic unit-resolution centroid files whose positive
//! scans are moved by +0.24 Da and negative scans by -0.12 Da: each side gives the bytes of the single spec on that polarity plus the side it
//! took, a file of one polarity picks its own side, and a file with both and no polarity asked is exit 2 (`err.mz.offset.polarity`).

use std::path::PathBuf;

use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter, Options};

use crate::{execute, Outcome};

const POS: f64 = 0.24;
const NEG: f64 = -0.12;
const SCANS: usize = 160;
const SPEC: &str = "+:auto:130.2,-:auto:130.2";

/// The true m/z of the ions and the scan of their apex.
fn ions() -> Vec<(f64, usize)> {
    (0..6)
        .map(|k| (130.2 + 9.7 * k as f64, 20 + 24 * k))
        .collect()
}

/// Scan `i` has the polarity `pols[i % len]` and the shift of that polarity.
fn mzml(pols: &[i8]) -> Vec<u8> {
    let head = Header {
        run: "p".into(),
        ..Default::default()
    };
    let mut w = MzmlWriter::with_options(Vec::new(), &head, Options::default()).unwrap();
    w.open_spectra(SCANS).unwrap();
    for i in 0..SCANS {
        let pol = pols[i % pols.len()];
        let shift = if pol > 0 { POS } else { NEG };
        let (mz, y): (Vec<f64>, Vec<f32>) = ions()
            .into_iter()
            .map(|(mz, apex)| {
                let x = (i as f64 - apex as f64) / 4.0;
                (mz + shift, (2e5 * (-0.5 * x * x).exp() + 20.0) as f32)
            })
            .unzip();
        let sign = if pol > 0 { "+" } else { "-" };
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 0.5 + 0.01 * i as f64,
            polarity: pol,
            profile: false,
            filter: format!("{sign} c ESI Q1MS [100.000-400.000]"),
            precursor: None,
            mz,
            intensity: y,
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// A folder with `mixed.mzML` (both polarities), `pos.mzML` and `neg.mzML`.
fn files(tag: &str) -> (PathBuf, [String; 3]) {
    let dir = std::env::temp_dir().join(format!("mzlab_mzpol_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, pols: &[i8]| {
        let f = dir.join(name);
        std::fs::write(&f, mzml(pols)).unwrap();
        f.display().to_string()
    };
    let all = [
        write("mixed.mzML", &[1, -1]),
        write("pos.mzML", &[1]),
        write("neg.mzML", &[-1]),
    ];
    (dir, all)
}

fn cli(args: &[&str]) -> Outcome {
    execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn text(o: &Outcome) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn number(json: &str, key: &str) -> f64 {
    let at = json.find(&format!("\"{key}\":")).unwrap() + key.len() + 3;
    json[at..]
        .split([',', '}'])
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn xic(f: &str, spec: &str, more: &[&str]) -> Outcome {
    let mut a = vec![
        "trace",
        "xic",
        f,
        "--mz",
        "139.9",
        "--da",
        "0.3",
        "--mz-offset",
        spec,
    ];
    a.extend(more);
    cli(&a)
}

/// The members the side adds to the evidence object.
fn side(sign: &str, from: &str) -> String {
    format!(",\"polarity\":\"{sign}\",\"polarity_from\":\"{from}\"}}")
}

#[test]
fn each_polarity_of_a_mixed_file_is_the_single_spec_plus_the_side_taken() {
    let (dir, f) = files("xic");
    for (sign, want) in [("+", POS), ("-", NEG)] {
        let polar = xic(&f[0], SPEC, &["--polarity", sign]);
        let single = xic(&f[0], "auto:130.2", &["--polarity", sign]);
        assert_eq!(polar.code, 0, "{}", polar.stderr);
        let (p, s) = (text(&polar), text(&single));
        assert!((number(&p, "mz_offset_da") - want).abs() < 0.02, "{p}");
        // the same bytes but the two members that name the side
        assert_eq!(p.replacen(&side(sign, "asked"), "}", 1), s);
        assert!(
            polar.stderr.contains(&format!(", polarity {sign})")),
            "{}",
            polar.stderr
        );
        // the plan measures it as the run does
        let plan = xic(&f[0], SPEC, &["--polarity", sign, "--dry-run"]);
        assert_eq!(plan.code, 0, "{}", plan.stderr);
        assert!(
            text(&plan).contains(&side(sign, "asked")),
            "{}",
            text(&plan)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_of_one_polarity_takes_its_side_and_a_mixed_one_needs_polarity() {
    let (dir, f) = files("pick");
    for (file, sign, da) in [(&f[1], "+", "0.2"), (&f[2], "-", "-0.1")] {
        let o = xic(file, "+:0.2,-:-0.1", &[]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        let j = text(&o);
        assert!(j.contains(&format!("\"mz_offset_da\":{da},")), "{j}");
        assert!(j.contains(&side(sign, "file")), "{j}");
        assert!(o.stderr.contains("from the file"), "{}", o.stderr);
    }
    for more in [&[][..], &["--dry-run"][..]] {
        let o = xic(&f[0], SPEC, more);
        assert_eq!(o.code, 2, "{}", o.stderr);
        assert!(o.stderr.contains("err.mz.offset.polarity"), "{}", o.stderr);
    }
    // a bad per-polarity text is a usage error before any file is read
    for bad in ["+:0.1,+:0.2", "+:0.7", "+:auto:", "*:0.1"] {
        assert_eq!(xic(&f[0], bad, &["--polarity", "+"]).code, 2, "{bad}");
        let o = cli(&["features", &f[1], "--mz-offset", bad, "--dry-run"]);
        assert_eq!(o.code, 2, "features {bad}: {}", o.stderr);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn features_reads_each_file_with_the_side_of_its_polarity() {
    let (dir, f) = files("feat");
    let report = dir.join("report.json").display().to_string();
    let run = |files: &[&str], spec: &str, more: &[&str]| {
        let mut a = vec!["features"];
        a.extend(files);
        a.extend(["--mz-offset", spec, "--report", &report]);
        a.extend(more);
        let o = cli(&a);
        (
            o.code,
            text(&o),
            o.stderr,
            std::fs::read_to_string(&report).unwrap_or_default(),
        )
    };
    // a negative file alone: the table of the single spec, the report names the side taken from the file
    let (code, polar, err, rep) = run(&[&f[2]], SPEC, &[]);
    assert_eq!(code, 0, "{err}");
    let (_, single, _, _) = run(&[&f[2]], "auto:130.2", &[]);
    assert_eq!(polar, single);
    assert!(rep.contains(&side("-", "file")), "{rep}");
    assert!((number(&rep, "mz_offset_da") - NEG).abs() < 0.02, "{rep}");
    // the mixed file with a preset: the side of the preset
    let (code, polar, err, rep) = run(&[&f[0]], SPEC, &["--preset", "pos"]);
    assert_eq!(code, 0, "{err}");
    let (_, single, _, _) = run(&[&f[0]], "auto:130.2", &["--preset", "pos"]);
    assert_eq!(polar, single);
    assert!(rep.contains(&side("+", "asked")), "{rep}");
    // the mixed file without one: exit 2, the detection refuses to mix the two polarities before the offset is asked its side
    let (code, _, err, _) = run(&[&f[0]], SPEC, &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("err.flow.detect.polarity"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}
