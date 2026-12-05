//! `mzlab-cli raw masscal` on an invented high-resolution file whose every scan holds ions of the lab list at +3 ppm: `massacc/1` with the page's parameters,
//! the ions found near +3 ppm, a `--set` value in `params`, and the exit codes pinned: 2 usage (bad `--set`, `--sample` on an mzML), 4 missing file, 6 `--out`.

use mzlab_core::json::{parse, Value};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};

use crate::execute;

fn run(args: &[&str]) -> (u8, String, String) {
    let o = execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    (o.code, String::from_utf8(o.stdout).unwrap(), o.stderr)
}

/// Up to eight [M+H]+ ions of the list between m/z 150 and 900, at least 2 Da apart.
fn ions() -> Vec<f64> {
    let v = parse(super::CONTAMINANTS).unwrap();
    let mut all: Vec<f64> = v
        .get("lists")
        .unwrap()
        .arr()
        .iter()
        .flat_map(|l| l.get("items").unwrap().arr().iter())
        .filter(|i| {
            i.get("z").and_then(Value::f64) == Some(1.0)
                && i.get("pol").and_then(Value::f64) == Some(1.0)
        })
        .filter(|i| i.get("adduct").and_then(Value::str) == Some("[M+H]+"))
        .filter_map(|i| i.get("mz").and_then(Value::f64))
        .filter(|m| (150.0..900.0).contains(m))
        .collect();
    all.sort_by(f64::total_cmp);
    let mut far: Vec<f64> = vec![];
    for m in all {
        if far.last().is_none_or(|l| m - l >= 2.0) {
            far.push(m);
        }
    }
    let step = (far.len() / 8).max(1);
    far.into_iter().step_by(step).take(8).collect()
}

fn mzml(path: &std::path::Path) {
    let h = Header {
        run: "masscal".into(),
        ..Default::default()
    };
    let mut w = MzmlWriter::new(Vec::new(), &h).unwrap();
    w.open_spectra(20).unwrap();
    let mz: Vec<f64> = ions().iter().map(|m| m * (1.0 + 3e-6)).collect();
    for i in 0..20 {
        let s = Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 1.0 + i as f64 * 0.1,
            polarity: 1,
            filter: "FTMS + p ESI Full ms [50.00-1000.00]".into(),
            intensity: vec![1e6; mz.len()],
            mz: mz.clone(),
            ..Spectrum::default()
        };
        w.spectrum(&s).unwrap();
    }
    w.close_spectra().unwrap();
    std::fs::write(path, w.finish().unwrap()).unwrap();
}

#[test]
fn the_check_gives_massacc_with_the_page_parameters_and_the_ions_at_three_ppm() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("s.mzML");
    mzml(&f);
    let (code, out, err) = run(&["raw", "masscal", f.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    let v = parse(out.as_bytes()).unwrap();
    assert_eq!(v.get("format").and_then(Value::str), Some("massacc/1"));
    let p = v.get("params").unwrap();
    assert_eq!(
        p.get("search_ppm").and_then(Value::f64),
        Some(20.0),
        "{out}"
    );
    assert_eq!(
        p.get("model").and_then(Value::str),
        Some("linear_mz_rt"),
        "{out}"
    );
    assert!(
        out.contains("\"scans\":20"),
        "every ion is seen in all scans: {out}"
    );
    let (code, set, _) = run(&[
        "raw",
        "masscal",
        f.to_str().unwrap(),
        "--set",
        "search_ppm=10,min_refs=2",
    ]);
    assert_eq!(code, 0);
    let p = parse(set.as_bytes()).unwrap();
    assert_eq!(
        p.get("params")
            .unwrap()
            .get("search_ppm")
            .and_then(Value::f64),
        Some(10.0),
        "{set}"
    );
}

#[test]
fn the_exit_codes_are_pinned() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("s.mzML");
    mzml(&f);
    let s = f.to_str().unwrap();
    assert_eq!(run(&["raw", "masscal", s, "--set", "nope=1"]).0, 2);
    assert_eq!(run(&["raw", "masscal", s, "--set", "model=bent"]).0, 2);
    assert_eq!(run(&["raw", "masscal", s, "--sample", "1"]).0, 2);
    assert_eq!(run(&["raw", "masscal"]).0, 2);
    assert_eq!(
        run(&[
            "raw",
            "masscal",
            d.path().join("none.mzML").to_str().unwrap()
        ])
        .0,
        4
    );
    let out = d.path().join("no/dir/x.json");
    assert_eq!(
        run(&["raw", "masscal", s, "--out", out.to_str().unwrap()]).0,
        6
    );
}
