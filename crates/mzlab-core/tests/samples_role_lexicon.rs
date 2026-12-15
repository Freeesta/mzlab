//! The multilingual blank/QC/wash lexicon against invented names labelled by hand (`tests/dati/role_lexicon_labels.json`): every decision
//! must agree, and the precision, recall and abstentions are reported by role and language (`-- --nocapture`).

use mzlab_core::json::{parse, Value};
use mzlab_core::samples::{role_suggest_route, suggest_role};
use std::collections::BTreeMap;

fn labels() -> Vec<Value> {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/dati/role_lexicon_labels.json"
    );
    parse(&std::fs::read(p).unwrap()).unwrap().arr().to_vec()
}

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::str)
}

#[test]
fn every_labelled_name_gets_its_decision_and_the_accuracy_is_reported() {
    // (role, lang) -> (true positives, false positives, false negatives, abstentions)
    let mut m: BTreeMap<(String, String), [u32; 4]> = BTreeMap::new();
    for l in labels() {
        let (name, lang) = (s(&l, "name").unwrap(), s(&l, "lang").unwrap());
        let cand = l.get("candidate").and_then(Value::bool) == Some(true);
        let got = suggest_role(name, cand);
        let want_decision = s(&l, "decision").unwrap();
        assert_eq!(got.decision, want_decision, "{name}: {got:?}");
        let want_role = s(&l, "role");
        if want_decision == "suggest" {
            assert_eq!(got.role.as_deref(), want_role, "{name}");
        }
        if let Some(st) = s(&l, "subtype") {
            assert_eq!(got.subtype.as_deref(), Some(st), "{name}");
        }
        if let Some(lv) = s(&l, "level") {
            assert_eq!(got.level.as_deref(), Some(lv), "{name}");
        }
        if l.get("pooled").and_then(Value::bool) == Some(true) {
            assert!(got.pooled, "{name}");
        }
        // the span points at the phrase as written
        if let Some(ph) = &got.phrase {
            let c: String = name
                .chars()
                .skip(got.start)
                .take(got.end - got.start)
                .collect();
            assert_eq!(&c, ph, "{name}");
        }
        let role = want_role
            .or(got.role.as_deref())
            .unwrap_or("review")
            .to_string();
        let e = m.entry((role, lang.to_string())).or_default();
        match (want_decision, got.decision) {
            ("suggest", "suggest") => e[0] += 1,
            ("none", "suggest") => e[1] += 1,
            ("suggest", _) => e[2] += 1,
            (_, "ambiguous" | "review") => e[3] += 1,
            _ => {}
        }
    }
    println!("role lang TP FP FN abstain");
    for ((role, lang), [tp, fp, f_n, ab]) in &m {
        println!("{role} {lang} {tp} {fp} {f_n} {ab}");
        assert_eq!((*fp, *f_n), (0, 0), "{role} {lang}");
    }
}

#[test]
fn candidates_answer_only_when_asked() {
    assert_eq!(suggest_role("空白样_01", false).decision, "none");
    assert_eq!(suggest_role("空白样_01", true).decision, "suggest");
    assert!(suggest_role("空白样_01", true).candidate);
}

#[test]
fn the_route_gives_stable_keys_and_leaves_the_current_role_beside() {
    let out = role_suggest_route(r#"{"names":["Bianco solvente_1.mzML","Smp_1"]}"#).unwrap();
    assert_eq!(
        out,
        r#"{"suggestions":[{"current":"blank","decision":"suggest","end":15,"file":"Bianco solvente_1.mzML","lang":"it","level":null,"phrase":"Bianco solvente","pooled":false,"reason":null,"role":"blank","start":0,"status":"validated","subtype":"solvent"},{"current":"sample","decision":"none","end":0,"file":"Smp_1","lang":null,"level":null,"phrase":null,"pooled":false,"reason":null,"role":null,"start":0,"status":"validated","subtype":null}]}"#
    );
}

#[test]
fn review_findings_stay_fixed() {
    // another Latin letter does not cut a word: `QCa` is no `QC`
    for n in ["QC\u{103}.mzML", "blank\u{103}", "QCa\u{306}"] {
        assert_eq!(suggest_role(n, false).decision, "none", "{n}");
    }
    // a definitive word beside an ambiguous one decides, in either order
    for n in ["B_blank.mzML", "blank_B.mzML"] {
        let s = suggest_role(n, false);
        assert_eq!(
            (s.decision, s.role.as_deref()),
            ("suggest", Some("blank")),
            "{n}"
        );
    }
    assert_eq!(suggest_role("B_01", false).decision, "ambiguous");
    // pooled is read from any QC hit
    for n in ["QC_pool_QC.mzML", "pool_QC_QC.mzML"] {
        assert!(suggest_role(n, false).pooled, "{n}");
    }
}

#[test]
fn a_corroborated_blank_word_still_conflicts_with_a_qc_word() {
    let s = suggest_role("blanco_pos_QC.mzML", false);
    assert_eq!((s.decision, s.reason), ("review", Some("mixed-roles")));
    // the language and status follow the phrase that is shown
    let p = suggest_role("qualitatskontrolle_pool_QC.mzML", false);
    assert_eq!((p.pooled, p.lang.as_deref()), (true, Some("en")));
}

#[test]
fn an_absent_subtype_is_no_conflict_and_the_named_one_is_shown() {
    let s = suggest_role("blanco_pos_solvent_blank.mzML", false);
    assert_eq!(
        (s.decision, s.subtype.as_deref()),
        ("suggest", Some("solvent"))
    );
    let two = suggest_role("solvent blank matrix blank", false);
    assert_eq!(two.decision, "review");
}
