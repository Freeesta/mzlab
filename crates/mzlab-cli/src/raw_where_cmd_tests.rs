//! `raw where` on two synthetic mzML files, one holding the mass (apex at 3.0 min, fragmented every cycle) and one not: the rows are the bytes of
//! `/api/rawms2?op=where`, the file without signal keeps its row, found nowhere is exit 0 with `found_anywhere` false, bad asks have their exits.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::extract::tests::{dir, page_routes, run};
use mzlab_core::json::{parse, Value};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::routes::Query;

/// 100 cycles of an MS1 scan (a peak of `mz` rising at 3.0 min) and one product-ion scan of precursor `mz`; `with` false leaves the peak out.
fn file(d: &std::path::Path, name: &str, mz: f64, with: bool) -> String {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "r".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(200).unwrap();
    let mut k = 0;
    for i in 0..100 {
        let rt = 2.0 + i as f64 * 0.02;
        let h = (30.0 * (-((rt - 3.0) / 0.1f64).powi(2) / 2.0).exp()).round() * 200.0;
        for (level, prec, y) in [(1, None, h as f32 * 2.0), (2, Some(mz), 400.0)] {
            let s = Spectrum {
                index: k,
                id: format!("scan={}", k + 1),
                level,
                rt: rt + 0.005 * level as f64,
                polarity: 1,
                precursor: if with { prec } else { prec.map(|_| 700.0) },
                mz: vec![if with { mz } else { 500.0 }],
                intensity: vec![y],
                ..Default::default()
            };
            w.spectrum(&s).unwrap();
            k += 1;
        }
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
    let d = dir("where");
    let (a, b) = (
        file(&d, "a.mzML", 250.3, true),
        file(&d, "b.mzML", 250.3, false),
    );
    let o = run(&["raw", "where", &a, &b, "--mz", "250.3"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v = json(&o);
    assert_eq!(v.get("schema").unwrap().str(), Some("raw-where/1"));
    let rows = v.get("rows").unwrap().arr();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].get("found").unwrap().bool(), Some(true));
    assert!((rows[0].get("apex_rt").unwrap().f64().unwrap() - 3.0).abs() < 0.03);
    assert_eq!(rows[0].get("ms2_count").unwrap().f64(), Some(100.0));
    assert_eq!(rows[1].get("found").unwrap().bool(), Some(false));
    assert_eq!(rows[1].get("ms2_count").unwrap().f64(), Some(0.0));
    let s = v.get("summary").unwrap();
    assert_eq!(s.get("n_found").unwrap().f64(), Some(1.0));
    // the row of the first file is the route's, key for key after `file` and `sample`
    let route = page_routes(&a)
        .raw_ms2_route(&Query::parse("op=where&mz=250.3"))
        .unwrap()
        .unwrap();
    let row = &route[route.find("\"rows\":[{").unwrap() + 9..route.len() - 2];
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(out.contains(row), "{row}\n{out}");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn found_nowhere_is_exit_0_and_bad_asks_have_their_exits() {
    let d = dir("whereexit");
    let a = file(&d, "a.mzML", 250.3, true);
    let o = run(&["raw", "where", &a, "--mz", "400"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(
        json(&o)
            .get("summary")
            .unwrap()
            .get("found_anywhere")
            .unwrap()
            .bool(),
        Some(false)
    );
    assert_eq!(run(&["raw", "where", &a]).code, 2);
    assert_eq!(run(&["raw", "where", "--mz", "250"]).code, 2);
    assert_eq!(run(&["raw", "where", &a, "--mz", "abc"]).code, 2);
    assert_eq!(run(&["raw", "where", "/nope.mzML", "--mz", "250"]).code, 4);
    let plan = run(&["raw", "where", &a, "--mz", "250", "--dry-run"]);
    assert_eq!(plan.code, 0);
    assert!(String::from_utf8(plan.stdout)
        .unwrap()
        .contains("raw-plan/1"));
    let _ = std::fs::remove_dir_all(d);
}
