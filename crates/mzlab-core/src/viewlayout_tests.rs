#![allow(clippy::unwrap_used, clippy::indexing_slicing)]
use super::check;

fn doc(s: &str) -> (serde_json::Value, bool) {
    let (t, ok) = check(s.as_bytes()).unwrap();
    (serde_json::from_str(&t).unwrap(), ok)
}

#[test]
fn a_valid_layout_is_ok_and_keeps_the_names_it_was_made_on() {
    let (d, ok) = doc(
        r#"{"schema":"layout/1","name":"ten XICs","made_on":["a.mzML"],"panels":[{"type":"chrom","trace":"TIC","level":1},{"type":"xic","mz":"302.1","tol":"0.5 Da","rt_range":["1","2.5"],"row":0}]}"#,
    );
    assert!(ok);
    assert_eq!(d["panels"], 2);
    assert_eq!(d["made_on"][0], "a.mzML");
    assert_eq!(d["unknown"].as_array().unwrap().len(), 0);
}

#[test]
fn an_unknown_key_is_reported_and_never_fatal() {
    let (d, ok) =
        doc(r#"{"schema":"layout/1","future":1,"panels":[{"type":"spec","colour":"red"}]}"#);
    assert!(ok);
    assert_eq!(
        d["unknown"],
        serde_json::json!(["/future", "/panels/0/colour"])
    );
}

#[test]
fn a_wrong_type_is_a_problem_row_with_its_place() {
    let (d, ok) = doc(
        r#"{"schema":"layout/1","panels":[{"type":"xic","mz":302.1,"rt_range":["1"],"level":1.5},{"type":"pie"},{}]}"#,
    );
    assert!(!ok);
    let rows: Vec<(String, String)> = d["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["key"].as_str().unwrap().into(),
                p["place"].as_str().unwrap().into(),
            )
        })
        .collect();
    assert!(rows.contains(&("layout.notText".into(), "/panels/0/mz".into())));
    assert!(rows.contains(&("layout.notPair".into(), "/panels/0/rt_range".into())));
    assert!(rows.contains(&("layout.notCount".into(), "/panels/0/level".into())));
    assert!(rows.contains(&("layout.badType".into(), "/panels/1/type".into())));
    assert!(rows.contains(&("layout.missing".into(), "/panels/2/type".into())));
}

#[test]
fn text_that_is_not_a_layout_is_an_error() {
    assert!(check(b"nope").is_err());
    assert!(check(br#"{"schema":"other/1"}"#).is_err());
    assert!(check(br#"{"panels":[]}"#).is_err());
}

#[test]
fn a_missing_panels_list_is_a_problem_and_an_empty_one_is_fine() {
    assert!(!doc(r#"{"schema":"layout/1"}"#).1);
    assert!(doc(r#"{"schema":"layout/1","panels":[]}"#).1);
}
