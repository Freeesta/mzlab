//! `features.ms2_link@1` in a plan over the synthetic fixtures of `crates/mzlab-feat/tests/data/ms2links` (invented ions, made here: a DDA file, a
//! dedicated MS2 file at two CEs, a table of three rows): the links, their provenance and parity, the manual decisions and their outcome, the same
//! bytes as the committed golden (`links.json`, the one the browser test compares with). `MZLAB_REGEN=1` rewrites the fixtures and the golden.

use std::path::{Path, PathBuf};

use mzlab_core::json::{parse, Value};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter, SpectrumExtra};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_DETECTED};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mzlab-feat/tests/data/ms2links")
}

/// (level, rt, precursor, ce, polarity): the scans of a file.
type Sc = (u8, f64, Option<f64>, Option<f64>, i8);

fn mzml(run: &str, scans: &[Sc]) -> Vec<u8> {
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: run.into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(scans.len()).unwrap();
    for (i, &(level, rt, precursor, ce, polarity)) in scans.iter().enumerate() {
        let peaks: &[(f64, f32)] = if level == 1 {
            &[(250.0801, 4e5), (300.1235, 5e5), (400.2001, 3e5)]
        } else {
            &[(100.05, 900.0 + i as f32), (150.1, 400.0)]
        };
        let sp = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level,
            rt,
            polarity,
            precursor,
            mz: peaks.iter().map(|p| p.0).collect(),
            intensity: peaks.iter().map(|p| p.1).collect(),
            ..Spectrum::default()
        };
        w.spectrum_with(
            &sp,
            &SpectrumExtra {
                ce,
                ..SpectrumExtra::default()
            },
        )
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// DDA: survey scans and MS2 of row 1 (twice, CE 25), of row 3 outside the RT window, of an ion that is no row.
fn dda() -> Vec<u8> {
    mzml(
        "dda",
        &[
            (1, 1.0, None, None, 1),
            (2, 1.05, Some(300.1236), Some(25.0), 1),
            (2, 1.15, Some(300.1234), Some(25.0), 1),
            (1, 2.0, None, None, 1),
            (2, 3.5, Some(400.2002), Some(25.0), 1),
            (2, 3.6, Some(510.3), Some(25.0), 1),
        ],
    )
}

/// A dedicated MS2 injection (no survey scans, unit resolution): row 2 at CE 10 and 20, a negative scan of row 3 at its RT.
fn ms2() -> Vec<u8> {
    mzml(
        "ms2",
        &[
            (2, 1.95, Some(250.2), Some(10.0), 1),
            (2, 2.0, Some(250.2), Some(20.0), 1),
            (2, 2.05, Some(250.2), Some(10.0), 1),
            (2, 3.02, Some(400.4), Some(15.0), -1),
        ],
    )
}

fn table() -> Vec<u8> {
    let mut t = Aligned::with_capacity(1, 3);
    for (mz, rt) in [(300.1235, 1.1), (250.0801, 2.0), (400.2001, 3.0)] {
        t.mz.push(mz);
        t.rt.push(rt);
        t.area.push(1e5);
        t.height.push(1e4);
        t.apex_rt.push(rt as f32);
        t.width.push(0.1);
        t.state.push(CELL_DETECTED);
    }
    let origin = Origin {
        inputs: vec![("dda.mzML".into(), "00".repeat(32))],
        ..Origin::default()
    };
    // a table of both polarities (the fixture has a negative scan): the link keeps the scans of the polarity of the table
    let mut recipe = Recipe::default();
    recipe.detect.polarity = None;
    write_table(&t, &recipe, &origin)
}

/// An unlink of the DDA link of row 1, a link of the CE 15 scan to row 3, a link that finds no scan and one to a row the table lacks.
const DECISIONS: &str = r#"{"schema":"ms2links/1","decisions":[{"op":"unlink","row":1,"file":"dda.mzML","precursor":300.1235,"ce":25},{"op":"link","row":3,"file":"ms2.mzML","precursor":400.4,"ce":15,"note":"checked by eye"},{"op":"link","row":1,"file":"ms2.mzML","precursor":300.12},{"op":"unlink","row":9,"file":"dda.mzML","precursor":300.1}]}
"#;

fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("dda.mzML", dda()),
        ("ms2.mzML", ms2()),
        (
            "table.mzfeat",
            crate::tests::version_free::version_free(&table()),
        ),
        ("decisions.json", DECISIONS.as_bytes().to_vec()),
    ]
}

fn plan(decisions: bool, params: &str) -> String {
    let (input, port) = if decisions {
        (
            r#",{"name":"decisions.json","type":"report"}"#,
            r#","decisions":"file:decisions.json""#,
        )
    } else {
        ("", "")
    };
    format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"dda.mzML","type":"mzml"}},{{"name":"ms2.mzML","type":"mzml"}},{{"name":"table.mzfeat","type":"table"}}{input}],"steps":[
        {{"id":"idx","step":"index.mzidx@1","in":{{"source":["file:dda.mzML","file:ms2.mzML"]}}}},
        {{"id":"m","step":"features.ms2_link@1","in":{{"index":["idx.index"],"table":"file:table.mzfeat"{port}}},"params":{params}}}]}}"#
    )
}

fn run(tag: &str, decisions: bool, params: &str) -> String {
    let d = std::env::temp_dir().join(format!("mzlab_cli_ms2links_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    for (n, b) in fixtures() {
        std::fs::write(d.join(n), b).unwrap();
    }
    let (run, prov) = crate::flow::run_plan(
        plan(decisions, params).as_bytes(),
        &d,
        &d.join("work"),
        1,
        None,
    )
    .unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    let text = std::fs::read_to_string(d.join("work/m.json")).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    text
}

fn links(v: &Value) -> Vec<(i64, String, Option<f64>, i64, String)> {
    let s = |l: &Value, k: &str| l.get(k).and_then(Value::str).unwrap().to_string();
    v.get("links")
        .unwrap()
        .arr()
        .iter()
        .map(|l| {
            (
                l.get("row").and_then(Value::f64).unwrap() as i64,
                s(l, "file"),
                l.get("ce").and_then(Value::f64),
                l.get("n_scans").and_then(Value::f64).unwrap() as i64,
                s(l, "by"),
            )
        })
        .collect()
}

#[test]
fn the_fixtures_are_the_ones_made_here() {
    let regen = std::env::var_os("MZLAB_REGEN").is_some();
    for (n, b) in fixtures() {
        let p = data().join(n);
        if regen {
            std::fs::create_dir_all(data()).unwrap();
            std::fs::write(&p, &b).unwrap();
        }
        assert_eq!(
            std::fs::read(&p).unwrap(),
            b,
            "{n}: MZLAB_REGEN=1 rewrites it"
        );
    }
}

#[test]
fn rows_get_their_ms2_with_provenance_and_parity() {
    let v = parse(run("auto", false, "{}").as_bytes()).unwrap();
    assert_eq!(v.get("schema").and_then(Value::str), Some("ms2links/1"));
    let want = vec![
        (1, "dda.mzML".to_string(), Some(25.0), 2, "auto".to_string()),
        (2, "ms2.mzML".to_string(), Some(10.0), 2, "auto".to_string()),
        (2, "ms2.mzML".to_string(), Some(20.0), 1, "auto".to_string()),
        (3, "ms2.mzML".to_string(), Some(15.0), 1, "auto".to_string()),
    ];
    assert_eq!(links(&v), want);
    let l = &v.get("links").unwrap().arr()[0];
    assert_eq!(l.get("scans").unwrap().arr().len(), 2);
    assert_eq!(l.get("ion").and_then(Value::str), Some("[M+H]+"));
    assert_eq!(l.get("nominal_mass").and_then(Value::f64), Some(299.0));
    assert_eq!(l.get("n_parity").and_then(Value::str), Some("odd"));
    let neg = &v.get("links").unwrap().arr()[3];
    assert_eq!(neg.get("ion").and_then(Value::str), Some("[M-H]-"));
    let files = v.get("files").unwrap().arr();
    assert_eq!(files[0].get("kind").and_then(Value::str), Some("dda"));
    assert_eq!(files[1].get("kind").and_then(Value::str), Some("ms2"));
    assert_eq!(
        files[1].get("tol_unit").and_then(Value::str),
        Some("Da unit")
    );
    assert_eq!(
        files[0].get("sha256").and_then(Value::str).unwrap().len(),
        64
    );
    assert!(v
        .get("log")
        .unwrap()
        .arr()
        .iter()
        .all(|e| e.get("actor").and_then(Value::str) == Some("auto")));
}

#[test]
fn the_windows_are_parameters() {
    let v = parse(run("narrow", false, r#"{"rt_window":0.06,"tol_da":0.1}"#).as_bytes()).unwrap();
    // 0.1 Da drops the unit-resolution precursors of the MS2 file (0.12 and 0.2 away), 0.06 min keeps row 1 alone
    assert_eq!(
        links(&v),
        vec![(1, "dda.mzML".to_string(), Some(25.0), 2, "auto".to_string())]
    );
    assert_eq!(
        v.get("params")
            .unwrap()
            .get("rt_window")
            .and_then(Value::f64),
        Some(0.06)
    );
}

#[test]
fn decisions_are_applied_and_reported() {
    let text = run("dec", true, "{}");
    let v = parse(text.as_bytes()).unwrap();
    let want = vec![
        (2, "ms2.mzML".to_string(), Some(10.0), 2, "auto".to_string()),
        (2, "ms2.mzML".to_string(), Some(20.0), 1, "auto".to_string()),
        (3, "ms2.mzML".to_string(), Some(15.0), 1, "user".to_string()),
    ];
    assert_eq!(links(&v), want);
    let out: Vec<(bool, String)> = v
        .get("decisions")
        .unwrap()
        .arr()
        .iter()
        .map(|d| {
            (
                d.get("applied").and_then(Value::bool).unwrap(),
                d.get("why").and_then(Value::str).unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        out.iter().map(|o| o.0).collect::<Vec<_>>(),
        vec![true, true, false, false]
    );
    assert!(v
        .get("decisions")
        .unwrap()
        .arr()
        .iter()
        .all(|d| d.get("actor").and_then(Value::str) == Some("user")));
    // the golden the browser test compares with
    let golden = data().join("links.json");
    if std::env::var_os("MZLAB_REGEN").is_some() {
        std::fs::write(&golden, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(golden).unwrap(), text);
    assert_eq!(
        run("dec2", true, "{}"),
        text,
        "a second run writes the same bytes"
    );
}

#[test]
fn decide_appends_a_user_decision() {
    let one = mzlab_feat::ms2links::decide_text(
        b"",
        br#"{"op":"link","row":2,"file":"ms2.mzML","precursor":250.2,"ce":10}"#,
    )
    .unwrap();
    let two = mzlab_feat::ms2links::decide_text(
        one.as_bytes(),
        br#"{"op":"unlink","row":1,"file":"dda.mzML","precursor":300.12}"#,
    )
    .unwrap();
    let v = parse(two.as_bytes()).unwrap();
    assert_eq!(v.get("decisions").unwrap().arr().len(), 2);
    let bad = mzlab_feat::ms2links::decide_text(
        b"",
        br#"{"op":"move","row":2,"file":"a","precursor":1}"#,
    )
    .unwrap_err();
    assert_eq!(bad.key, "err.ms2links.decision");
}
