//! `tp.review@1` in a plan over the `.mzfeat` of the position tests: the decisions are matched to the rows by m/z and RT, checked with the rules of the
//! levels and written as `review/2` with the actor of each decision; the same bytes on every run, a `tpdec/1` file is read as the user's, an `agent` or
//! `auto` entry never overwrites a user decision (refused with its `err.*` key and listed), and a file that is not `tpdec/2` or `tpdec/1` is refused.

use std::path::Path;

use mzlab_feat::recipe::Recipe;

use crate::flow_position_tests::tp_file;

fn run(d: &Path, decisions: &str) -> Result<String, String> {
    std::fs::write(d.join("decisions.json"), decisions).unwrap();
    let plan = r#"{"format":"mzflow/2","inputs":[{"name":"tp.mzfeat","type":"tp"},{"name":"decisions.json","type":"transform"}],"steps":[
        {"id":"rev","step":"tp.review@1","in":{"tp":"file:tp.mzfeat","decisions":"file:decisions.json"},"params":{}}]}"#;
    let (done, prov) = crate::flow::run_plan(plan.as_bytes(), d, &d.join("work"), 1, None)
        .map_err(|e| e.key.to_string())?;
    if !done.skipped.is_empty() || prov.contains("\"error\"") {
        return Err(prov);
    }
    Ok(std::fs::read_to_string(d.join("work/rev.json")).unwrap())
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_review_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    std::fs::write(d.join("tp.mzfeat"), tp_file(&Recipe::default())).unwrap();
    d
}

#[test]
fn decisions_are_matched_checked_and_counted() {
    let d = dir("rules");
    let decisions = r#"{"schema":"tpdec/1","rows":{
        "100.0000@1.00":{"l":"3a","n":"  looks like a hydroxylation  "},
        "101.0000@1.00":{"l":"1","n":""},
        "999.0000@9.00":{"l":"nottp","n":"gone"},
        "100.0001@1.00":{"l":"9","n":""}}}"#;
    let got = run(&d, decisions).unwrap();
    assert!(got.starts_with("{\"schema\":\"review/2\""), "{got}");
    // a decision of the standard needs a marked standard, an unknown level and a row that is not there are listed and not counted
    assert!(
        got.contains("\"key\":\"101.0000@1.00\",\"id\":1")
            && got.contains("1 needs a standard marked"),
        "{got}"
    );
    assert!(
        got.contains("\"key\":\"999.0000@9.00\",\"id\":null")
            && got.contains("\"status\":\"unmatched\""),
        "{got}"
    );
    assert!(
        got.contains("\"note\":\"looks like a hydroxylation\""),
        "{got}"
    );
    assert!(
        got.contains("\"summary\":{\"decided\":1,\"not_tp\":0,\"refused\":1,\"unmatched\":2,\"user_kept\":0}"),
        "{got}"
    );
    assert_eq!(got, run(&d, decisions).unwrap());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn not_a_tp_is_counted_and_an_unknown_level_refused() {
    let d = dir("nottp");
    let got = run(
        &d,
        r#"{"schema":"tpdec/1","rows":{"100.0000@1.00":{"l":"nottp","n":""},"101.0000@1.00":{"l":"9","n":""}}}"#,
    )
    .unwrap();
    assert!(got.contains("unknown level"), "{got}");
    assert!(
        got.contains("\"summary\":{\"decided\":0,\"not_tp\":1,\"refused\":1,\"unmatched\":0,\"user_kept\":0}"),
        "{got}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_level_two_b_needs_a_proposed_level() {
    let d = dir("twob");
    let got = run(
        &d,
        r#"{"schema":"tpdec/1","rows":{"100.0000@1.00":{"l":"2b","n":""}}}"#,
    )
    .unwrap();
    let proposed = got
        .split("\"proposed\":\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .unwrap();
    let allowed = ["2a", "3a", "3b", "4"].contains(&proposed);
    assert_eq!(got.contains("\"status\":\"ok\""), allowed, "{got}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_file_that_is_not_tpdec_is_refused() {
    let d = dir("schema");
    assert!(run(&d, r#"{"schema":"other/1","rows":{}}"#).is_err());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_tpdec_one_decision_is_the_users() {
    let d = dir("v1actor");
    let got = run(
        &d,
        r#"{"schema":"tpdec/1","rows":{"100.0000@1.00":{"l":"nottp","n":""}}}"#,
    )
    .unwrap();
    assert!(
        got.contains("\"actor\":\"user\",\"status\":\"ok\""),
        "{got}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_agent_never_overwrites_a_user_decision() {
    let d = dir("actor");
    // row 100: the programme, then the user, then an agent (refused); row 101: an agent alone holds; row 102: an unknown actor
    let decisions = r#"{"schema":"tpdec/2","rows":{
        "100.0000@1.00":[{"l":"3a","n":"","a":"auto"},{"l":"nottp","n":"mine","a":"user"},{"l":"3b","n":"proposed","a":"agent"}],
        "101.0000@1.00":[{"l":"nottp","n":"","a":"agent"}],
        "999.0000@9.00":[{"l":"nottp","n":"","a":"robot"}]}}"#;
    let got = run(&d, decisions).unwrap();
    assert!(
        got.contains("\"level\":\"nottp\",\"note\":\"mine\",\"actor\":\"user\",\"status\":\"ok\""),
        "{got}"
    );
    assert!(
        got.contains("\"level\":\"3b\",\"note\":\"proposed\",\"actor\":\"agent\",\"status\":\"refused\",\"reason\":\"only the user changes a user decision\",\"err\":\"err.flow.review.user_decision\""),
        "{got}"
    );
    assert!(
        got.contains(
            "\"actor\":\"robot\",\"status\":\"refused\",\"reason\":\"unknown actor\",\"err\":\"\""
        ),
        "{got}"
    );
    assert!(
        got.contains("\"summary\":{\"decided\":0,\"not_tp\":2,\"refused\":2,\"unmatched\":0,\"user_kept\":1}"),
        "{got}"
    );
    assert_eq!(got, run(&d, decisions).unwrap());
    // the user may change their own decision and overrule an agent
    let mine = r#"{"schema":"tpdec/2","rows":{"100.0000@1.00":[{"l":"nottp","n":"","a":"agent"},{"l":"3a","n":"","a":"user"},{"l":"3b","n":"later","a":"user"}]}}"#;
    let got = run(&d, mine).unwrap();
    assert!(
        got.contains("\"level\":\"3b\",\"note\":\"later\",\"actor\":\"user\""),
        "{got}"
    );
    assert!(got.contains("\"user_kept\":0"), "{got}");
    let _ = std::fs::remove_dir_all(&d);
}
