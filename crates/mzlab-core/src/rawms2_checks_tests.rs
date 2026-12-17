//! `raw ms2 op=checks` on a made-up file: an MS1 scan with the isotope pattern of an ion formula and a co-isolated ion, and an MS2 scan of its precursor.
use crate::composition::Counts;
use crate::elements::parse_formula;
use crate::idxread::Index;
use crate::isoscore::fine_pattern;
use crate::json::{parse, Value};
use crate::mzml::Spectrum;
use crate::mzmlwrite::{Header, MzmlWriter, SpectrumExtra};
use crate::routes::{Query, Routes};

const ION: &str = "C10H15N2O";

fn counts(f: &str) -> Counts {
    parse_formula(f)
        .unwrap()
        .into_iter()
        .map(|(e, n)| (e, n as i64))
        .collect()
}

/// (precursor, file) with `chimeric` adding an ion of the same height 0.4 Da above the precursor.
fn file(chimeric: bool) -> (f64, Vec<u8>) {
    file_iso(chimeric, None)
}

/// The same file with the isolation half-width (m/z) written in the MS2 scan.
fn file_iso(chimeric: bool, iso_half: Option<f64>) -> (f64, Vec<u8>) {
    let pat = fine_pattern(&counts(ION), 1, 0.001).unwrap();
    let prec = pat[0].mz;
    let mut mz: Vec<f64> = pat.iter().map(|p| p.mz).collect();
    let mut y: Vec<f32> = pat.iter().map(|p| (p.rel * 1e4) as f32).collect();
    if chimeric {
        mz.insert(1, prec + 0.4);
        y.insert(1, y[0]);
    }
    let mut w = MzmlWriter::new(
        Vec::new(),
        &Header {
            run: "r".into(),
            ..Default::default()
        },
    )
    .unwrap();
    w.open_spectra(8).unwrap();
    for (k, (level, rt, precursor, mz, y)) in [
        (1u8, 1.0, None, mz, y),
        (2, 1.01, Some(prec), vec![50.0], vec![100.0]),
    ]
    .into_iter()
    .enumerate()
    {
        w.spectrum_with(
            &Spectrum {
                index: k,
                id: format!("scan={}", k + 1),
                level,
                rt,
                polarity: 1,
                precursor,
                mz,
                intensity: y,
                ..Default::default()
            },
            &SpectrumExtra {
                iso_half: if level == 2 { iso_half } else { None },
                ..Default::default()
            },
        )
        .unwrap();
    }
    w.close_spectra().unwrap();
    let b = w.finish().unwrap();
    let mut src = b.clone();
    let p = crate::upload::prepare(&mut src, b.len() as u64, "r.mzML").unwrap();
    (
        prec,
        crate::mzidx::build_mzml_to_vec(&p.table, &b, 64 << 20)
            .unwrap()
            .0,
    )
}

fn route(chimeric: bool, extra: &str) -> Value {
    route_iso(chimeric, None, extra)
}

fn route_iso(chimeric: bool, iso_half: Option<f64>, extra: &str) -> Value {
    let (prec, idx) = file_iso(chimeric, iso_half);
    let n = idx.len() as u64;
    let mut r = Routes::new(Index::open(idx, n).unwrap());
    let q = format!("precursor={prec}&{extra}");
    let t = crate::rawinfo::handle(&mut r, "/api/rawchecks", &Query::parse(&q))
        .unwrap()
        .unwrap();
    parse(t.as_bytes()).unwrap()
}

fn row(v: &Value) -> &Value {
    &v.get("rows").unwrap().arr()[0]
}

#[test]
fn a_pure_precursor_has_purity_one_and_the_right_formula_scores_above_a_wrong_one() {
    let v = route(false, &format!("ppm=5&formula={ION},C10H15Cl2N2O"));
    let r = row(&v);
    assert_eq!(r.get("purity").unwrap().f64(), Some(1.0), "{v:?}");
    assert_eq!(r.get("n_chimeric").unwrap().f64(), Some(0.0));
    assert_eq!(r.get("isotope_status").unwrap().str(), Some("ok"));
    let fits = r.get("isotope").unwrap().arr();
    let (a, b) = (
        fits[0].get("score").unwrap().f64().unwrap(),
        fits[1].get("score").unwrap().f64().unwrap(),
    );
    assert!(a > b, "right {a} wrong {b}");
    assert_eq!(
        v.get("summary").unwrap().get("verdict").unwrap().str(),
        Some("pure")
    );
}

#[test]
fn a_wide_window_that_takes_in_the_isotopes_of_the_target_stays_pure() {
    // a window of +-1.5 holds M+1 and M+2 of the target: they are the target itself, not a co-isolated ion
    let v = route_iso(false, Some(1.5), "ppm=5");
    let r = row(&v);
    let p = r.get("purity").unwrap().f64().unwrap();
    assert!(p > 0.999, "{p}");
    assert_eq!(r.get("window_assumed").unwrap().bool(), Some(false));
    // a real co-isolated ion in the same window still counts against it
    let c = route_iso(true, Some(1.5), "ppm=5");
    assert!(row(&c).get("purity").unwrap().f64().unwrap() < 0.6);
}

#[test]
fn a_co_isolated_ion_makes_the_scan_chimeric() {
    let v = route(true, "ppm=5");
    let r = row(&v);
    let p = r.get("purity").unwrap().f64().unwrap();
    assert!(p < 0.6 && p > 0.4, "{p}");
    assert_eq!(r.get("n_chimeric").unwrap().f64(), Some(1.0));
    assert_eq!(r.get("isotope_status").unwrap().str(), Some("no_formula"));
    assert_eq!(
        v.get("summary").unwrap().get("verdict").unwrap().str(),
        Some("chimeric")
    );
}

#[test]
fn unit_resolution_gives_purity_but_no_isotope_fit() {
    let v = route(false, &format!("formula={ION}"));
    let r = row(&v);
    assert_eq!(r.get("purity").unwrap().f64(), Some(1.0));
    assert_eq!(
        r.get("isotope_status").unwrap().str(),
        Some("low_resolution")
    );
    assert!(r.get("isotope").unwrap().arr()[0]
        .get("score")
        .unwrap()
        .f64()
        .is_none());
}

#[test]
fn a_neutral_formula_with_its_adduct_is_the_same_ion() {
    let a = route(false, "ppm=5&formula=C10H14N2O@[M%2BH]%2B");
    let b = route(false, &format!("ppm=5&formula={ION}"));
    let score = |v: &Value| {
        row(v).get("isotope").unwrap().arr()[0]
            .get("score")
            .unwrap()
            .f64()
    };
    assert!(score(&a).is_some());
    assert_eq!(score(&a), score(&b));
}
