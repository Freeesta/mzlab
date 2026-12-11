//! The standards table written from a sample table (`standards_csv`) on the synthetic series of `tests/data/quan_curve`.

use super::from_json;
use super::standards::standards_csv;

fn doc() -> Vec<super::Sample> {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/quan_curve/samples.json"
    );
    from_json(&std::fs::read(p).unwrap()).unwrap()
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn roles_and_concentrations_come_from_the_sample_table() {
    let got = standards_csv(&doc(), &names(&["std1", "std3", "blank1", "qc1", "u1"])).unwrap();
    let want = "sample,concentration,unit,role\nstd1,1,ng/mL,standard\nstd3,5,ng/mL,standard\nblank1,,,blank\nqc1,8,ng/mL,qc\nu1,,,sample\n";
    assert_eq!(got, want);
}

#[test]
fn a_standard_without_concentration_is_a_sample_and_an_unknown_name_has_no_row() {
    let got = standards_csv(&doc(), &names(&["std6", "extra", "std2.mzML"])).unwrap();
    assert_eq!(
        got,
        "sample,concentration,unit,role\nstd6,,,sample\nstd2.mzML,2,ng/mL,standard\n"
    );
}

#[test]
fn a_name_with_a_comma_is_quoted() {
    let mut d = doc();
    d[0].file = "a,b.mzML".into();
    let got = standards_csv(&d, &names(&["a,b"])).unwrap();
    assert_eq!(
        got,
        "sample,concentration,unit,role\n\"a,b\",1,ng/mL,standard\n"
    );
}
