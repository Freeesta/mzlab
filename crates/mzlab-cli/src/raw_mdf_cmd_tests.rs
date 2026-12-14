//! `raw mdf` on two synthetic mzML files: each row is the bytes of `/api/mdf`, the filter keeps only the peaks with the defect asked, and bad asks have
//! their exits.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::extract::tests::{dir, page_routes, run};
use mzlab_core::json::{parse, Value};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::routes::Query;

/// Ten MS1 scans with peaks at 150.30 (10 counts), 250.95 (`k` x 100 counts) and, when `with`, 412.97 (1000 counts).
fn file(d: &std::path::Path, name: &str, with: bool) -> String {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "r".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(10).unwrap();
    for i in 0..10 {
        let mut s = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 1.0 + i as f64 * 0.1,
            polarity: 1,
            mz: vec![150.30, 250.95],
            intensity: vec![10.0, 100.0 * (i + 1) as f32],
            ..Default::default()
        };
        if with {
            s.mz.push(412.97);
            s.intensity.push(1000.0);
        }
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    let f = d.join(name);
    std::fs::write(&f, w.finish().unwrap()).unwrap();
    f.to_string_lossy().into_owned()
}

fn json(o: &crate::Outcome) -> Value {
    parse(&o.stdout).unwrap_or_else(|e| panic!("{e:?}: {}", String::from_utf8_lossy(&o.stdout)))
}

#[test]
fn each_file_has_its_row_and_the_row_is_the_route_answer() {
    let d = dir("mdf");
    let (a, b) = (file(&d, "a.mzML", true), file(&d, "b.mzML", false));
    let o = run(&["raw", "mdf", &a, &b, "--md", "0.9-0.99", "--mz", "200,500"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = json(&o);
    assert_eq!(v.get("schema").unwrap().str(), Some("raw-mdf/1"));
    let rows = v.get("rows").unwrap().arr();
    assert_eq!(rows.len(), 2);
    let y = |r: &Value| -> Vec<f64> {
        r.get("y")
            .unwrap()
            .arr()
            .iter()
            .map(|x| x.f64().unwrap())
            .collect()
    };
    // the two defects 0.95 and 0.97 are in the window; 150.30 is not
    assert_eq!(y(&rows[0])[0], 1100.0);
    assert_eq!(y(&rows[1])[0], 100.0);
    let route = page_routes(&a)
        .mdf_route(&Query::parse("md=0.9-0.99&mz0=200&mz1=500"))
        .unwrap()
        .unwrap();
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(out.contains(&route[1..]), "{route}\n{out}");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn bad_asks_have_their_exits() {
    let d = dir("mdfexit");
    let a = file(&d, "a.mzML", true);
    assert_eq!(run(&["raw", "mdf", &a]).code, 2);
    assert_eq!(run(&["raw", "mdf", "--md", "0.9-0.99"]).code, 2);
    assert_eq!(run(&["raw", "mdf", &a, "--md", "0.99-0.9"]).code, 2);
    assert_eq!(
        run(&["raw", "mdf", &a, "--md", "0.9-0.99", "--polarity", "x"]).code,
        2
    );
    assert_eq!(
        run(&["raw", "mdf", "/nope.mzML", "--md", "0.9-0.99"]).code,
        4
    );
    let plan = run(&["raw", "mdf", &a, "--md", "0.9-0.99", "--dry-run"]);
    assert_eq!(plan.code, 0);
    assert!(String::from_utf8(plan.stdout)
        .unwrap()
        .contains("raw-plan/1"));
    let _ = std::fs::remove_dir_all(d);
}
