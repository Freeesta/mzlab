use super::*;

#[test]
fn a_request_gives_the_document() {
    // invented low-resolution peaks: the isotope score is off, purity is not
    let r = route(r#"{"precursor":300.2,"window":[299.7,301.2],"ms1":[[300.2,90],[300.9,10]],"formulas":["C10H13N2O"],"hr":false,"tag":{"s":1}}"#).unwrap();
    assert!(
        r.starts_with(r#"{"schema":"querychecks/1","tag":{"s":1},"precursor":300.2"#),
        "{r}"
    );
    assert!(
        r.contains(r#""purity":0.9"#) && r.contains(r#""score":null"#),
        "{r}"
    );
}

#[test]
fn bad_requests_give_one_key() {
    for b in [
        "",
        "{}",
        r#"{"precursor":-1,"ms1":[]}"#,
        r#"{"precursor":1,"ms1":[[1]]}"#,
        r#"{"precursor":1,"ms1":[],"charge":0}"#,
        r#"{"precursor":1,"ms1":[],"window":[2,1]}"#,
        r#"{"precursor":1,"ms1":[],"formulas":[3]}"#,
    ] {
        assert_eq!(route(b).unwrap_err().key, "err.querychk.query", "{b}");
    }
}
