//! The role words of a lab (`samples::RoleWords`, `--role dark=dc,dk`, the `model` op with `roles`): whole tokens, any case, ahead of the built-in
//! words, each use logged with the word and its span; without words every output keeps its bytes.

use mzlab_core::samples::{
    apply_model, model_route, order_for_roles, order_for_roles_with_words, propose,
    propose_explained, propose_explained_with_words, propose_with_words, to_json, RoleWords,
};

fn files(names: &[&str]) -> Vec<(String, String, String)> {
    names
        .iter()
        .map(|n| (n.to_string(), String::new(), String::new()))
        .collect()
}

fn words(specs: &[&str]) -> RoleWords {
    let mut w = RoleWords::default();
    for s in specs {
        w.add_spec(s).unwrap();
    }
    w
}

#[test]
fn a_word_is_a_whole_token_in_any_case_and_the_first_role_given_wins() {
    let w = words(&["dark=dc,dk", "std=ref"]);
    let hit = w.find("run/Smp_DC_t30min").unwrap();
    assert_eq!((hit.role, hit.start, hit.end), ("dark", 8, 10));
    // inside a longer token, or with digits after it, the word is no match
    assert!(
        w.find("Smp_dcx_t30").is_none()
            && w.find("Smp_dc2_t30").is_none()
            && w.find("adc").is_none()
    );
    // both roles in one name: the first role given wins, wherever its word is
    assert_eq!(w.find("ref_dk").unwrap().role, "dark");
    // synonyms are read as their role
    assert_eq!(words(&["control=c0"]).find("x_c0").unwrap().role, "dark");
    assert_eq!(words(&["standard=s5"]).find("x_s5").unwrap().role, "std");
}

#[test]
fn a_bad_role_or_word_is_refused_with_its_key() {
    let mut w = RoleWords::default();
    let e = w.add_spec("darkish=dc").unwrap_err();
    assert_eq!(
        (e.key, e.params[0].1.as_str()),
        ("error.badRole", "darkish")
    );
    assert_eq!(w.add_spec("dark").unwrap_err().key, "error.badRole");
    assert_eq!(w.add_spec("dark=d-c").unwrap_err().key, "error.badRoleWord");
    assert_eq!(w.add_spec("dark=dc,").unwrap_err().key, "error.badRoleWord");
}

#[test]
fn the_proposal_takes_the_word_before_the_built_in_rules_and_logs_it() {
    let names = [
        "Smp_dc_t30min",
        "Smp_t30min",
        "Smp_t30min",
        "Smp_ref",
        "Smp_QC",
        "Smp_qc_t10min",
    ];
    let w = words(&["dark=dc", "std=ref", "sample=qc"]);
    let (props, uses) = propose_explained_with_words(&files(&names), &w);
    let kinds: Vec<&str> = props.iter().map(|p| p.sample.kind.as_str()).collect();
    assert_eq!(
        kinds,
        ["dark", "sample", "sample", "std", "sample", "sample"]
    );
    // the dark keeps its time; a QC turned into a sample gets the time of its name, read now
    assert_eq!(props[0].sample.time_min, Some(30.0));
    assert_eq!(props[5].sample.time_min, Some(10.0));
    // the replicates are numbered with the new roles
    assert_eq!(
        (props[1].sample.replicate, props[2].sample.replicate),
        (1, 2)
    );
    // the kind span is the word's
    let kind = props[0]
        .positions
        .iter()
        .find(|p| p.field == "kind")
        .unwrap();
    assert_eq!((kind.start, kind.end), (4, 6));
    let logged: Vec<(&str, &str, &str, &str)> = uses
        .iter()
        .map(|u| {
            (
                u.file.as_str(),
                u.before.as_str(),
                u.role.as_str(),
                u.word.as_str(),
            )
        })
        .collect();
    assert_eq!(
        logged,
        [
            ("Smp_dc_t30min", "sample", "dark", "dc"),
            ("Smp_ref", "sample", "std", "ref"),
            ("Smp_QC", "qc", "sample", "QC"),
            ("Smp_qc_t10min", "qc", "sample", "qc")
        ]
    );
}

#[test]
fn without_words_the_proposal_is_the_built_in_one() {
    let names = [
        "MQ_H2O2_T00",
        "MQ_H2O2_D_T60",
        "MQ_BLK_1",
        "MQ_STD05",
        "QC_MQ",
    ];
    let (p, uses) = propose_with_words(&files(&names), &RoleWords::default());
    assert!(uses.is_empty());
    assert_eq!(to_json(&p), to_json(&propose(&files(&names))));
    let (e, _) = propose_explained_with_words(&files(&names), &RoleWords::default());
    assert_eq!(e, propose_explained(&files(&names)));
}

#[test]
fn the_model_op_without_roles_is_apply_model_and_with_roles_adds_the_log() {
    let req = r#"{"model":"{matrix}_{series}_T{time}","files":[{"name":"MQ_dc_T30","sha256":"","kind":""}]}"#;
    assert_eq!(model_route(req).unwrap(), apply_model(req).unwrap());
    let with = r#"{"roles":{"dark":["dc"]},"model":"{matrix}_{series}_T{time}","files":[{"name":"MQ_dc_T30","sha256":"","kind":""}]}"#;
    let got = model_route(with).unwrap();
    assert!(got.contains(r#""kind":"dark""#), "{got}");
    assert!(got.ends_with(r#","role_words":[{"before":"sample","end":5,"file":"MQ_dc_T30","role":"dark","start":3,"word":"dc"}]}"#), "{got}");
    // no model: the proposal with the words, the same samples as the command line
    let only = r#"{"roles":{"dark":"dc"},"files":[{"name":"MQ_dc_T30","sha256":"","kind":""}]}"#;
    let (cs, _) = propose_with_words(&files(&["MQ_dc_T30"]), &words(&["dark=dc"]));
    let want = format!(
        "{{\"samples\":{},\"positions\":[],\"unmatched\":[],\"role_words\":",
        to_json(&cs)
    );
    assert!(model_route(only).unwrap().starts_with(&want));
    // a samples/1 given: the words apply to its rows
    let doc = to_json(&propose(&files(&["MQ_dc_T30", "MQ_T30"])));
    let on_doc = model_route(&format!(
        r#"{{"roles":{{"blank":["dc"]}},"samples":{doc}}}"#
    ))
    .unwrap();
    assert!(
        on_doc.contains(r#""role":"blank","start":3,"word":"dc""#),
        "{on_doc}"
    );
    assert_eq!(
        model_route(r#"{"roles":{"nope":["x"]},"files":[]}"#)
            .unwrap_err()
            .key,
        "error.badRole"
    );
}

#[test]
fn the_pairing_proposes_a_missing_file_from_the_word_with_the_word_as_evidence() {
    let doc = to_json(&propose(&files(&["A_t30min"])));
    let names = vec!["A_t30min".to_string(), "B_dk_t30min".to_string()];
    let plain = order_for_roles(&doc, &names).unwrap();
    assert_eq!(
        (
            plain.notes[0].role.as_str(),
            plain.notes[0].evidence.as_str()
        ),
        ("sample", "")
    );
    let p = order_for_roles_with_words(&doc, &names, &words(&["dark=dk"])).unwrap();
    assert_eq!(
        (p.notes[0].role.as_str(), p.notes[0].evidence.as_str()),
        ("dark", "dk")
    );
    assert!(p.text.contains(r#""kind":"dark""#));
    assert_eq!(
        order_for_roles_with_words(&doc, &names, &RoleWords::default())
            .unwrap()
            .text,
        plain.text
    );
}
