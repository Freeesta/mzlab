//! The `states` member of an activity in `prov/1`: written for the steps that take a `states` parameter, in the order of the vocabulary, and nowhere else.

use super::states::{accepted, default_text, parse};
use super::*;

fn p(v: &str) -> Vec<(String, Value)> {
    vec![("states".to_string(), Value::Str(v.to_string()))]
}

#[test]
fn a_list_is_read_in_the_order_of_the_vocabulary() {
    assert_eq!(
        parse("na, forced;detected|forced"),
        Ok(vec!["detected", "forced", "na"])
    );
    assert_eq!(parse("fored"), Err("fored".to_string()));
    assert_eq!(parse(" , "), Err(String::new()));
}

#[test]
fn the_default_is_the_old_behaviour_and_a_bad_list_falls_back_to_it() {
    assert_eq!(accepted("quant.curve", &[]), Some(vec!["detected"]));
    assert_eq!(
        accepted("table.stats", &p("bogus")),
        accepted("table.stats", &[])
    );
    assert_eq!(
        accepted("table.stats", &p("forced,detected")),
        Some(vec!["detected", "forced"])
    );
    assert_eq!(accepted("table.pca", &[]), None);
    assert_eq!(default_text("quant.curve").as_deref(), Some("detected"));
}

#[test]
fn only_an_activity_with_states_writes_the_member() {
    let mut a = Activity {
        instance: "s".into(),
        step: "table.stats@1".into(),
        algorithm: None,
        preset: None,
        params: Vec::new(),
        params_sha256: "00".into(),
        estimates: Vec::new(),
        files: Vec::new(),
        states: Vec::new(),
        used: Vec::new(),
        generated: Vec::new(),
        ms: 0.0,
        heap_peak_bytes: None,
        mem: None,
        warnings: Vec::new(),
        error: None,
        cached: false,
        references: Vec::new(),
    };
    let mut run = Run::default();
    run.activities.push(a.clone());
    let plain = prov_json(&Agent::default(), None, &run);
    assert!(!plain.contains("\"states\""));
    a.states = vec!["detected".into(), "forced".into()];
    run.activities[0] = a;
    let with = prov_json(&Agent::default(), None, &run);
    assert!(with.contains(r#""params_sha256":"00","states":["detected","forced"],"used":[]"#));
}
