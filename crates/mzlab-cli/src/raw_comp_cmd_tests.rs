//! `raw companions` on synthetic mzML files: the +22 and +17 ions are companions with their relation, the unrelated +1 ion is not, a `--list` replaces the
//! adducts and losses, three files give the cross-file correlation, and a badly asked or unreadable input has its exit code.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::super::extract::tests::{dir, run};
use mzlab_core::json::{parse, Value};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

fn json(o: &crate::Outcome) -> Value {
    parse(&o.stdout).unwrap_or_else(|e| panic!("{e:?}: {}", String::from_utf8_lossy(&o.stdout)))
}

fn g(a: f64, c: f64, i: usize) -> f32 {
    (a * (-((i as f64 - c) / 4.0).powi(2) / 2.0).exp()).round() as f32 * 200.0
}

/// 160 scans every 0.02 min from 1.0 min: M at 200.07 (height `m` ions, apex 2.6 min), +22 and +17 at 40 % and 16 % of M on the same profile, a
/// flickering +1 ion over the peak, one ion per scan at 300. Written as `name` in `d`.
pub(crate) fn file(d: &std::path::Path, name: &str, m: f64) -> String {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "r".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(160).unwrap();
    for i in 0..160 {
        let s = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 1.0 + i as f64 * 0.02,
            polarity: 1,
            mz: vec![200.07, 201.07, 217.07, 222.07, 300.0],
            intensity: vec![
                g(m, 80.0, i),
                if (72..88).contains(&i) {
                    (i % 2) as f32 * 600.0
                } else {
                    0.0
                },
                g(m * 0.16, 80.0, i),
                g(m * 0.4, 80.0, i),
                200.0,
            ],
            ..Default::default()
        };
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    let f = d.join(name);
    std::fs::write(&f, w.finish().unwrap()).unwrap();
    f.to_string_lossy().into_owned()
}

const ASK: [&str; 4] = ["--mz", "200.07", "--rt", "2.4,2.8"];

fn masses(r: &Value) -> Vec<(i64, String)> {
    r.get("rows")
        .unwrap()
        .arr()
        .iter()
        .map(|x| {
            (
                x.get("mz").unwrap().f64().unwrap() as i64,
                x.get("relation").unwrap().str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn the_companions_of_m_across_three_files() {
    let d = dir("rawcomp3");
    let files: Vec<String> = [("a.mzML", 30.0), ("b.mzML", 50.0), ("c.mzML", 80.0)]
        .iter()
        .map(|(n, m)| file(&d, n, *m))
        .collect();
    let mut a = vec!["raw", "companions"];
    a.extend(files.iter().map(String::as_str));
    a.extend(ASK);
    let o = run(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = json(&o);
    assert_eq!(v.get("schema").unwrap().str(), Some("raw-companions/1"));
    let r = &v.get("results").unwrap().arr()[0];
    assert_eq!(r.get("file").unwrap().str(), Some("a.mzML"));
    assert_eq!(
        masses(r),
        vec![(217, "adduct_nh4".into()), (222, "adduct_na".into())]
    );
    assert_eq!(r.get("n_rows").unwrap().f64(), Some(2.0));
    let across = v.get("across").unwrap().arr();
    assert_eq!(across.len(), 2);
    assert_eq!(across[1].get("n_files").unwrap().f64(), Some(3.0));
    assert!(across[1].get("r_across_files").unwrap().f64().unwrap() > 0.99);
    let choices = v.get("provenance").unwrap().get("choices").unwrap();
    assert!(format!("{choices:?}").contains("mz_range"));
    // --limit cuts the printed rows only
    let mut b = a.clone();
    b.extend(["--limit", "1"]);
    let r = &json(&run(&b)).get("results").unwrap().arr()[0].clone();
    assert_eq!(r.get("rows").unwrap().arr().len(), 1);
    assert_eq!(r.get("truncated").unwrap().bool(), Some(true));
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_list_replaces_the_adducts_and_losses() {
    let d = dir("rawcomplist");
    let f = file(&d, "a.mzML", 50.0);
    let csv = d.join("l.csv");
    std::fs::write(&csv, "name;delta\nsodium;+Na-H\n").unwrap();
    let mut a = vec!["raw", "companions", f.as_str()];
    a.extend(ASK);
    let csv_s = csv.display().to_string();
    a.extend(["--list", csv_s.as_str()]);
    let o = run(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = json(&o);
    let r = &v.get("results").unwrap().arr()[0];
    assert_eq!(
        masses(r),
        vec![(217, "unknown".into()), (222, "sodium".into())]
    );
    assert!(v
        .get("query")
        .unwrap()
        .get("list")
        .unwrap()
        .get("sha256")
        .is_some());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn bad_asks_and_missing_inputs_have_their_exit_codes() {
    let d = dir("rawcompbad");
    let f = file(&d, "a.mzML", 50.0);
    let code = |extra: &[&str]| {
        let mut a = vec!["raw", "companions", f.as_str()];
        a.extend_from_slice(extra);
        run(&a).code
    };
    assert_eq!(code(&["--rt", "2,3"]), 2);
    assert_eq!(code(&["--mz", "200"]), 2);
    assert_eq!(code(&["--mz", "200", "--rt", "2,3", "--set", "nope=1"]), 2);
    assert_eq!(
        code(&["--mz", "200", "--rt", "2,3", "--set", "weak_r=0.9"]),
        2
    );
    assert_eq!(
        code(&["--mz", "200", "--rt", "2,3", "--mz-range", "1,5000"]),
        2
    );
    assert_eq!(
        code(&["--mz", "200", "--rt", "2,3", "--list", "/nonexistent/l.csv"]),
        4
    );
    assert_eq!(
        run(&[
            "raw",
            "companions",
            "/nonexistent/x.mzML",
            "--mz",
            "200",
            "--rt",
            "2,3"
        ])
        .code,
        4
    );
    let bad = d.join("b.raw");
    std::fs::write(&bad, b"\x00\x01garbage").unwrap();
    let mut a = vec!["raw", "companions", f.as_str()];
    let bad_s = bad.display().to_string();
    a.push(bad_s.as_str());
    a.extend(ASK);
    let o = run(&a);
    assert_eq!(o.code, 1, "{}", o.stderr);
    assert!(json(&o).get("files").unwrap().arr()[1]
        .get("error")
        .is_some());
    // the plan reads no peak
    let mut p = vec!["raw", "companions", f.as_str()];
    p.extend(ASK);
    p.push("--dry-run");
    let o = run(&p);
    assert_eq!(o.code, 0);
    assert_eq!(json(&o).get("schema").unwrap().str(), Some("raw-plan/1"));
    let _ = std::fs::remove_dir_all(d);
}
