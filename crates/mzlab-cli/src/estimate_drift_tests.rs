//! The RT drift of `estimate` on synthetic high-resolution series: the same eight ions in every file, each file moved in RT by a known amount, so the shifts the
//! command reports can be compared with the ones that were put in. A steady series and a file with too few anchors prove nothing is proposed on noise.

use super::{run, Value};
use mzlab_core::json;
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

/// The ions: m/z and the RT of the apex in the first file, minutes.
const IONS: [(f64, f64); 8] = [
    (150.0912, 2.0),
    (181.0721, 3.0),
    (212.1033, 4.0),
    (243.1345, 5.0),
    (274.1457, 6.0),
    (305.1769, 7.0),
    (336.2081, 8.0),
    (367.2393, 9.0),
];

/// One file whose ions of `ions` sit `shift` minutes later than in `IONS`, plus `slope` minutes per minute of RT after the first ion (a drift that grows along the run).
fn mzml(shift: f64, slope: f64, ions: &[(f64, f64)]) -> Vec<u8> {
    let head = Header {
        run: "d".into(),
        ..Default::default()
    };
    let mut w = MzmlWriter::new(Vec::new(), &head).unwrap();
    let n = 270;
    w.open_spectra(n).unwrap();
    // a floor of random low peaks (the same in every file), so the noise level of the file can be told from the ions
    let mut state = 7u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    for i in 0..n {
        let rt = 0.5 + 0.05 * i as f64;
        let mut peaks: Vec<(f64, f32)> = ions
            .iter()
            .enumerate()
            .map(|(k, &(m, at))| {
                let h = 1.0e6 * (1.0 - 0.05 * k as f64);
                (
                    m,
                    (h * (-0.5 * ((rt - at - shift - slope * (at - 2.0)) / 0.07).powi(2)).exp())
                        as f32,
                )
            })
            .filter(|p| p.1 > 50.0)
            .collect();
        peaks.extend((0..300).map(|_| (100.0 + 300.0 * next(), (100.0 + 400.0 * next()) as f32)));
        peaks.sort_by(|a, b| a.0.total_cmp(&b.0));
        w.spectrum(&Spectrum {
            index: i,
            id: format!("sample=1 period=1 cycle={} experiment=1", i + 1),
            level: 1,
            rt,
            polarity: 1,
            profile: false,
            filter: "FTMS + p ESI Full ms [100.0000-400.0000]".into(),
            precursor: None,
            mz: peaks.iter().map(|p| p.0).collect(),
            intensity: peaks.iter().map(|p| p.1).collect(),
            wide: None,
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// One file of a series: its shift, its slope and its ions.
type Spec<'a> = (f64, f64, &'a [(f64, f64)]);

fn series(tag: &str, files: &[(f64, &[(f64, f64)])]) -> (std::path::PathBuf, Vec<String>) {
    let slopes: Vec<Spec> = files.iter().map(|&(s, i)| (s, 0.0, i)).collect();
    series_slope(tag, &slopes)
}

/// As `series`, each file with a `(shift, slope, ions)`.
fn series_slope(tag: &str, files: &[Spec]) -> (std::path::PathBuf, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("mzlab_rtd_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let paths = files
        .iter()
        .enumerate()
        .map(|(k, (shift, slope, ions))| {
            let f = dir.join(format!("d{k}.mzML"));
            std::fs::write(&f, mzml(*shift, *slope, ions)).unwrap();
            f.display().to_string()
        })
        .collect();
    (dir, paths)
}

fn estimate(files: &[String], extra: &[&str]) -> crate::Outcome {
    let mut a: Vec<&str> = files.iter().map(String::as_str).collect();
    a.extend(extra);
    run(&a)
}

fn member(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::f64).unwrap_or(f64::NAN)
}

#[test]
fn a_known_drift_is_measured_per_file_and_proposes_piecewise_with_its_evidence() {
    let (dir, files) = series("known", &[(0.0, &IONS), (0.3, &IONS), (0.6, &IONS)]);
    let o = estimate(&files, &["--json"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let d = json::parse(&o.stdout).unwrap();
    let drift = d.get("drift").unwrap();
    assert_eq!(
        drift.get("reference").and_then(Value::str),
        Some("d0.mzML"),
        "the first of the files with most anchors"
    );
    assert_eq!(member(drift, "drifting"), 2.0);
    let f = drift.get("files").unwrap().arr();
    assert_eq!(f[0].get("status").and_then(Value::str), Some("reference"));
    for (k, want) in [(1, 0.3), (2, 0.6)] {
        assert_eq!(f[k].get("status").and_then(Value::str), Some("drifts"));
        assert!(member(&f[k], "anchors") >= 6.0, "{:?}", f[k]);
        assert!((member(&f[k], "median") - want).abs() < 0.03, "{:?}", f[k]);
    }
    assert!((member(drift, "max_shift") - 0.6).abs() < 0.03);
    // a proposal per instance of the two steps that carry `rt_warp`, never applied, with its numbers
    let sets: Vec<&str> = d
        .get("params")
        .unwrap()
        .arr()
        .iter()
        .filter(|p| p.get("from").and_then(Value::str) == Some("drift"))
        .filter_map(|p| p.get("set").and_then(Value::str))
        .collect();
    assert_eq!(sets, ["union.rt_warp=piecewise", "align.rt_warp=piecewise"]);
    let table = String::from_utf8(estimate(&files, &[]).stdout).unwrap();
    assert!(
        table.contains("--set union.rt_warp=piecewise   # drift: 2 of 2 file(s) move at least 3 anchors by 0.1 min or more from d0.mzML"),
        "{table}"
    );
    // the same bytes twice
    assert_eq!(estimate(&files, &["--json"]).stdout, o.stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_steady_series_has_the_numbers_and_no_proposal() {
    let (dir, files) = series("steady", &[(0.0, &IONS), (0.02, &IONS), (-0.03, &IONS)]);
    let d = json::parse(&estimate(&files, &["--json"]).stdout).unwrap();
    let drift = d.get("drift").unwrap();
    assert_eq!(member(drift, "drifting"), 0.0);
    assert!(member(drift, "max_shift") < 0.1);
    assert!(drift.get("files").unwrap().arr()[1..]
        .iter()
        .all(|f| f.get("status").and_then(Value::str) == Some("steady")));
    assert!(!d
        .get("params")
        .unwrap()
        .arr()
        .iter()
        .any(|p| p.get("from").and_then(Value::str) == Some("drift")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_with_too_few_matching_anchors_is_named_not_used() {
    let (dir, files) = series("few", &[(0.0, &IONS), (0.5, &IONS[..2]), (0.5, &IONS)]);
    let d = json::parse(&estimate(&files, &["--json"]).stdout).unwrap();
    let f = d.get("drift").unwrap().get("files").unwrap().arr();
    assert_eq!(f[1].get("status").and_then(Value::str), Some("few"));
    assert_eq!(f[2].get("status").and_then(Value::str), Some("drifts"));
    assert_eq!(member(d.get("drift").unwrap(), "drifting"), 1.0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn one_file_has_no_drift_member() {
    let (dir, files) = series("one", &[(0.0, &IONS)]);
    let d = json::parse(&estimate(&files, &["--json"]).stdout).unwrap();
    assert_eq!(d.get("drift"), Some(&Value::Null));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn emit_set_names_the_instances_of_the_plan_with_the_evidence_as_a_comment() {
    let (dir, files) = series("plan", &[(0.0, &IONS), (0.4, &IONS), (0.8, &IONS)]);
    let plan = dir.join("plan.json");
    std::fs::write(
        &plan,
        r#"{"schema":"mzflow/2","steps":[{"id":"u","step":"features.union@1","in":{}}]}"#,
    )
    .unwrap();
    let p = plan.display().to_string();
    let text = String::from_utf8(estimate(&files, &["--emit-set", &p]).stdout).unwrap();
    assert!(
        text.contains("--set u.rt_warp=piecewise   # drift: 2 of 2 file(s)"),
        "{text}"
    );
    assert!(!text.contains("align.rt_warp"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_larger_moved_removes_the_proposal_and_the_limits_are_printed() {
    let (dir, files) = series("moved", &[(0.0, &IONS), (0.3, &IONS), (0.6, &IONS)]);
    let proposals = |v: &Value| {
        v.get("params")
            .unwrap()
            .arr()
            .iter()
            .filter(|p| p.get("from").and_then(Value::str) == Some("drift"))
            .count()
    };
    let base = json::parse(&estimate(&files, &["--json"]).stdout).unwrap();
    assert_eq!(proposals(&base), 2);
    // the defaults are printed, and a smaller `--moved` or another `--search` keeps the proposal
    assert_eq!(member(base.get("drift").unwrap(), "moved"), 0.1);
    let small =
        json::parse(&estimate(&files, &["--moved", "0.2", "--search", "0.7", "--json"]).stdout)
            .unwrap();
    assert_eq!(proposals(&small), 2);
    assert_eq!(member(small.get("drift").unwrap(), "search"), 0.7);
    // above the largest shift (0.6 min) no file drifts and nothing is proposed
    let big = json::parse(&estimate(&files, &["--moved", "0.9", "--json"]).stdout).unwrap();
    assert_eq!(member(big.get("drift").unwrap(), "moved"), 0.9);
    assert_eq!(member(big.get("drift").unwrap(), "drifting"), 0.0);
    assert_eq!(proposals(&big), 0);
    // a bad value is a usage error, exit 2
    for (opt, bad) in [("--moved", "0"), ("--moved", "abc"), ("--search", "-1")] {
        assert_eq!(estimate(&files, &[opt, bad]).code, 2, "{opt} {bad}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn drift_sets(v: &Value) -> Vec<String> {
    v.get("params")
        .unwrap()
        .arr()
        .iter()
        .filter(|p| p.get("from").and_then(Value::str) == Some("drift"))
        .filter_map(|p| p.get("set").and_then(Value::str).map(String::from))
        .collect()
}

#[test]
fn a_drift_that_grows_along_the_run_names_loess_for_align_and_keeps_piecewise_for_union() {
    // shifts from 0.1 to 0.8 min across the ions: the spread is far over the median
    let (dir, files) = series_slope(
        "curve",
        &[(0.0, 0.0, &IONS), (0.1, 0.1, &IONS), (0.1, 0.12, &IONS)],
    );
    let d = json::parse(&estimate(&files, &["--json"]).stdout).unwrap();
    assert_eq!(
        drift_sets(&d),
        ["union.rt_warp=piecewise", "align.rt_warp=loess"]
    );
    let curve = d.get("drift").unwrap().get("curve").unwrap();
    assert_eq!(member(curve, "spread_ratio"), 1.0);
    assert_eq!(member(curve, "rival_share"), 0.25);
    assert_eq!(member(curve, "files"), 2.0);
    let align = d
        .get("params")
        .unwrap()
        .arr()
        .iter()
        .find(|p| p.get("set").and_then(Value::str) == Some("align.rt_warp=loess"))
        .unwrap();
    let evidence = align
        .get("evidence")
        .and_then(Value::str)
        .unwrap()
        .to_string();
    assert!(
        evidence.contains("drift unevenly") && evidence.contains("rivals"),
        "{evidence}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_steady_offset_stays_piecewise_for_align_too() {
    let (dir, files) = series("offset", &[(0.0, &IONS), (0.3, &IONS), (0.6, &IONS)]);
    let d = json::parse(&estimate(&files, &["--json"]).stdout).unwrap();
    assert_eq!(
        drift_sets(&d),
        ["union.rt_warp=piecewise", "align.rt_warp=piecewise"]
    );
    assert_eq!(
        member(d.get("drift").unwrap().get("curve").unwrap(), "files"),
        0.0
    );
    let _ = std::fs::remove_dir_all(&dir);
}
