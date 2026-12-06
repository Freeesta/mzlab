//! `raw profile` on synthetic ion-count files: a series that rises and three washes that decay, the rows equal to those of `raw xic` for the same
//! files, the files not in `samples/1`, and the exit codes of a missing `--samples`, a missing document, a bad value and two masses.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::extract::tests::{dir, run};
use mzlab_core::json::{parse, Value};
use mzlab_core::mzml::Spectrum;
use mzlab_core::mzmlwrite::{Header, MzmlWriter};
use mzlab_core::samples::{to_json, Sample};

/// 200 SIM scans (200 cps per ion) with a peak of `top` ions at m/z 250.3 around 2.7 min and one ion at 150.3 in every scan.
pub(crate) fn series_mzml(top: f64) -> Vec<u8> {
    let h = Header {
        run: "r".into(),
        ..Default::default()
    };
    let mut w = MzmlWriter::new(Vec::new(), &h).unwrap();
    w.open_spectra(200).unwrap();
    for i in 0..200 {
        let x = (i as f64 - 85.0) / 3.0;
        let ions = (top * (-x * x).exp()).round();
        w.spectrum(&Spectrum {
            index: i,
            id: format!("scan={}", i + 1),
            level: 1,
            rt: 1.0 + i as f64 * 0.02,
            polarity: 1,
            filter: "+ SIM ms [150.000-251.000]".into(),
            mz: vec![150.3, 250.3],
            intensity: vec![200.0, (ions * 200.0) as f32],
            ..Default::default()
        })
        .unwrap();
    }
    w.close_spectra().unwrap();
    w.finish().unwrap()
}

/// Series A at 0, 1, 2 and 4 h (no peak, then a rise) and three washes after it (decay); `X.mzML` is not in the samples document.
pub(crate) fn campaign(tag: &str) -> (std::path::PathBuf, Vec<String>, String) {
    let d = dir(tag);
    let plan: [(&str, f64, Option<f64>); 8] = [
        ("A0.mzML", 0.0, Some(0.0)),
        ("A2.mzML", 12.0, Some(2.0)),
        ("A1.mzML", 6.0, Some(1.0)),
        ("A4.mzML", 20.0, Some(4.0)),
        ("W1.mzML", 20.0, None),
        ("W2.mzML", 4.0, None),
        ("W3.mzML", 0.0, None),
        ("X.mzML", 9.0, None),
    ];
    let (mut files, mut cs) = (Vec::new(), Vec::new());
    for (k, (name, top, t)) in plan.iter().enumerate() {
        let f = d.join(name);
        std::fs::write(&f, series_mzml(*top)).unwrap();
        files.push(f.to_string_lossy().into_owned());
        if *name == "X.mzML" {
            continue;
        }
        let mut c = Sample::new(name, "", k as u32 + 1);
        match t {
            Some(t) => {
                c.series = "A".into();
                c.set_time(Some(*t), "h");
            }
            None => {
                c.kind = "blank".into();
                c.blank_kind = Some("wash".into());
            }
        }
        cs.push(c);
    }
    let s = d.join("samples.json");
    std::fs::write(&s, to_json(&cs)).unwrap();
    (d, files, s.to_string_lossy().into_owned())
}

fn json(o: &crate::Outcome) -> Value {
    assert_eq!(o.code, 0, "{}", o.stderr);
    parse(&o.stdout).unwrap()
}

fn ask<'a>(files: &'a [String], samples: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut a = vec!["raw", "profile"];
    a.extend(files.iter().map(String::as_str));
    a.extend([
        "--mz",
        "250.3",
        "--rt",
        "2.4,3.0",
        "--da",
        "0.3",
        "--samples",
        samples,
    ]);
    a.extend(extra);
    a
}

#[test]
fn a_series_rises_the_washes_decay_and_the_rows_are_those_of_raw_xic() {
    let (_d, files, samples) = campaign("rawprofile");
    let v = json(&run(&ask(&files, &samples, &[])));
    assert_eq!(v.get("schema").unwrap().str(), Some("raw-profile/1"));
    let series = v.get("series").unwrap().arr();
    let shape = |i: usize| series[i].get("shape").unwrap().str().unwrap();
    assert_eq!((shape(0), shape(1)), ("rise", "decay"), "{:?}", series);
    assert_eq!(series[0].get("x_values").unwrap().arr().len(), 4);
    assert_eq!(series[1].get("role").unwrap().str(), Some("wash"));
    let rows = v.get("rows").unwrap().arr();
    let order: Vec<&str> = rows
        .iter()
        .map(|r| r.get("file").unwrap().str().unwrap())
        .collect();
    assert_eq!(
        order,
        ["A0.mzML", "A1.mzML", "A2.mzML", "A4.mzML", "W1.mzML", "W2.mzML", "W3.mzML"]
    );
    assert_eq!(
        v.get("warnings")
            .unwrap()
            .arr()
            .last()
            .unwrap()
            .get("key")
            .unwrap()
            .str(),
        Some("warn.raw.profile.notInSamples")
    );
}

#[test]
fn the_rows_are_those_of_raw_xic_and_the_shape_thresholds_are_set_keys() {
    let (_d, files, samples) = campaign("rawprofile_rows");
    let v = json(&run(&ask(&files, &samples, &[])));
    let rows = v.get("rows").unwrap().arr();
    // the value and the verdict of each row are the raw xic row of that file
    let mut xa = vec!["raw", "xic"];
    xa.extend(files.iter().map(String::as_str));
    xa.extend(["--mz", "250.3", "--rt", "2.4,3.0", "--da", "0.3"]);
    let x = json(&run(&xa));
    for r in rows {
        let f = r.get("file").unwrap().str().unwrap();
        let xr = x
            .get("rows")
            .unwrap()
            .arr()
            .iter()
            .find(|y| y.get("file").unwrap().str() == Some(f))
            .unwrap();
        assert_eq!(
            r.get("value").unwrap().f64(),
            xr.get("area").unwrap().f64(),
            "{f}"
        );
        assert_eq!(
            r.get("verdict").unwrap().str(),
            xr.get("verdict").unwrap().str(),
            "{f}"
        );
    }
    assert!(
        rows[0].get("ul").unwrap().f64().is_some(),
        "the empty time zero has an upper limit"
    );
    // the shape thresholds are --set keys next to those of raw xic; the defaults are printed
    let v = json(&run(&ask(
        &files,
        &samples,
        &["--set", "rho_min=0.99,min_sn=3", "--quantity", "height"],
    )));
    assert_eq!(v.get("quantity").unwrap().str(), Some("height"));
    assert_eq!(
        v.get("shape_set").unwrap().get("rho_min").unwrap().f64(),
        Some(0.99)
    );
    assert_eq!(
        v.get("query")
            .unwrap()
            .get("set")
            .unwrap()
            .get("flat_ratio")
            .unwrap()
            .f64(),
        Some(1.5)
    );
}

#[test]
fn the_exit_codes_of_raw_profile() {
    let (_d, files, samples) = campaign("rawprofile_exit");
    let mut a = ask(&files, &samples, &[]);
    a.truncate(a.len() - 2);
    assert_eq!(run(&a).code, 2, "no --samples");
    assert_eq!(run(&ask(&files, "/nonexistent/s.json", &[])).code, 4);
    assert_eq!(
        run(&ask(&files, &samples, &["--quantity", "volume"])).code,
        2
    );
    assert_eq!(
        run(&ask(&files, &samples, &["--set", "flat_ratio=0.5"])).code,
        2
    );
    assert_eq!(run(&ask(&files, &samples, &["--set", "nope=1"])).code, 2);
    let mut two = ask(&files, &samples, &[]);
    let at = two.iter().position(|x| *x == "250.3").unwrap();
    two[at] = "250.3,150.3";
    assert_eq!(run(&two).code, 2);
    let bad = format!("{samples}.bad");
    std::fs::write(&bad, "{}").unwrap();
    assert_eq!(run(&ask(&files, &bad, &[])).code, 2);
    let p = json(&run(&ask(&files, &samples, &["--dry-run"])));
    assert_eq!(p.get("schema").unwrap().str(), Some("raw-plan/1"));
}

#[test]
fn figure_writes_the_svg_of_the_route_and_names_it() {
    let (d, files, samples) = campaign("rawprofile_fig");
    let path = d.join("profile.svg");
    let ps = path.to_string_lossy().into_owned();
    let o = run(&ask(&files, &samples, &["--figure", &ps]));
    let v = json(&o);
    let svg = std::fs::read_to_string(&path).unwrap();
    let f = v.get("figure").unwrap();
    assert_eq!(f.get("path").unwrap().str(), Some(ps.as_str()));
    assert_eq!(f.get("bytes").unwrap().f64(), Some(svg.len() as f64));
    assert_eq!(
        f.get("sha256").unwrap().str(),
        Some(mzlab_core::budget::sha256_hex(svg.as_bytes()).as_str())
    );
    // the drawing of the document's own body: the bytes the route answers with figure=1
    let text = String::from_utf8(o.stdout).unwrap();
    let s = text.find(",\"shape_set\":").unwrap();
    let body =
        &text[text[..s].rfind("\"quantity\":").unwrap()..text.find(",\"warnings\":").unwrap()];
    assert_eq!(mzlab_core::rawprofile::figure(body), svg);
    assert!(svg.contains("Series A (sample): rise</text>"), "{svg}");
    assert!(svg.contains("wash: decay</text>"), "{svg}");
    // without the flag there is no member; a path that cannot be written is exit 6
    let plain = json(&run(&ask(&files, &samples, &[])));
    assert!(plain.get("figure").is_none());
    let bad = d.join("no/such/dir/p.svg");
    let bs = bad.to_string_lossy().into_owned();
    assert_eq!(run(&ask(&files, &samples, &["--figure", &bs])).code, 6);
}
