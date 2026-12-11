//! The calibration line from the sample table (`curve_route`) on `tests/data/quan_curve`: the same bytes as the line from a standards CSV written by
//! hand, and the answer kept as a golden file that the app and the site are compared with (`MZLAB_UPDATE_GOLDEN=1` rewrites it).

use mzlab_core::json::{Out, Value};

use super::curve_route::{answer, route};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/quan_curve/");

fn read(n: &str) -> String {
    std::fs::read_to_string(format!("{DIR}{n}"))
        .unwrap()
        .replace("\r\n", "\n")
}

fn body(params: &str) -> String {
    let mut o = Out::default();
    o.raw("{\"params\":").raw(params);
    o.raw(",\"responses\":").str(&read("peaks.csv"));
    o.raw(",\"standards\":").str(&read("samples.json"));
    o.raw("}");
    o.0
}

const PARAMS: &str = r#"{"istd":"IS","weight":"1/x","exclude":"A|std5|tip clogged"}"#;

#[test]
fn the_sample_table_gives_the_line_of_the_same_standards_written_by_hand() {
    let by_hand = "sample,concentration,unit,role\nstd1,1,ng/mL,standard\nstd2,2,ng/mL,standard\nstd3,5,ng/mL,standard\n\
                   std4,10,ng/mL,standard\nstd5,20,ng/mL,standard\nblank1,,,blank\nqc1,8,ng/mL,qc\nu1,,,sample\nu2,,,sample\nu3,,,sample\nstd6,,,sample\n";
    let params = match mzlab_core::json::parse(PARAMS.as_bytes()).unwrap() {
        Value::Obj(o) => o,
        _ => unreachable!(),
    };
    let want = answer(&params, read("peaks.csv").as_bytes(), by_hand.as_bytes()).unwrap();
    assert_eq!(route(&body(PARAMS)).unwrap(), want);
}

#[test]
fn the_answer_is_the_golden_file() {
    let got = route(&body(PARAMS)).unwrap();
    let path = format!("{DIR}answer.json");
    if std::env::var_os("MZLAB_UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert_eq!(got, read("answer.json"));
    assert!(
        got.contains("warn.flow.curve.unlisted"),
        "the name no file matches is said"
    );
}

#[test]
fn a_body_without_standards_is_refused_with_its_key() {
    let e = route(r#"{"responses":"sample,label,area\n"}"#).unwrap_err();
    assert_eq!(e.key, "err.flow.curve.standards");
}
