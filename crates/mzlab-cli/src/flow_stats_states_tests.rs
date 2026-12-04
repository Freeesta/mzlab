//! The `states` parameter of `table.stats@1`: the default keeps the bytes of a run without it and `prov/1` names the states used; a narrower list turns the
//! cells in the other states into missing areas, in the plan and in the function the browser calls, with the same bytes.

use std::path::Path;

use super::{campioni_2, design, rows, NAMES};
use mzlab_core::design as core_design;
use mzlab_core::samples as core_samples;
use mzlab_feat::recipe::Recipe;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED, CELL_FILLED};

/// The invented areas of `flow_stats_tests`, with the cells of the first treatment file filled in (gap filling) instead of detected.
pub(crate) fn table() -> Vec<u8> {
    let rows = rows();
    let mut t = Aligned::with_capacity(NAMES.len(), rows.len());
    for (i, areas) in rows.iter().enumerate() {
        t.mz.push(200.0 + 10.0 * i as f64);
        t.rt.push(5.0 + i as f64);
        for (f, &a) in areas.iter().enumerate() {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(5.0);
            t.width.push(0.1);
            t.state.push(match (a > 0.0, f == 4) {
                (false, _) => CELL_ABSENT,
                (true, true) => CELL_FILLED,
                (true, false) => CELL_DETECTED,
            });
        }
    }
    let origin = Origin {
        inputs: NAMES
            .iter()
            .map(|n| (n.to_string(), String::new()))
            .collect(),
        ..Origin::default()
    };
    write_table(&t, &Recipe::default(), &origin)
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!(
        "mzlab_cli_stats_states_{tag}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    std::fs::write(d.join("table.mzfeat"), table()).unwrap();
    std::fs::write(d.join("design.json"), core_design::to_json(&design())).unwrap();
    std::fs::write(d.join("samples.json"), core_samples::to_json(&campioni_2())).unwrap();
    d
}

/// The text of the step and the `prov/1` of the run.
fn run(d: &Path, params: &str) -> (String, String) {
    let plan = format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"table.mzfeat","type":"table"}},{{"name":"samples.json","type":"samples"}},{{"name":"design.json","type":"design"}}],"steps":[
        {{"id":"s","step":"table.stats@1","in":{{"table":"file:table.mzfeat","samples":"file:samples.json","design":"file:design.json"}},"params":{params}}}]}}"#
    );
    let (_, prov) = crate::flow::run_plan(plan.as_bytes(), d, &d.join("work"), 1, None).unwrap();
    let text = std::fs::read_to_string(d.join("work/s.json")).unwrap_or_default();
    (text, prov)
}

fn browser(states: Option<&str>) -> String {
    let params = match states {
        Some(s) => vec![("states".to_string(), mzlab_core::json::Value::Str(s.into()))],
        None => Vec::new(),
    };
    let samples = core_samples::to_json(&campioni_2());
    let design = core_design::to_json(&design());
    mzlab_feat::flow_stat::stats_text(&params, &table(), samples.as_bytes(), design.as_bytes())
        .unwrap()
}

#[test]
fn the_default_accepts_every_state_and_the_record_names_them() {
    let d = dir("default");
    let (text, prov) = run(&d, "{}");
    assert!(
        prov.contains(r#""states":["detected","forced","filled","absent","na"]"#),
        "{prov}"
    );
    let (all, prov) = run(&d, r#"{"states":"na,absent,filled,forced,detected"}"#);
    assert_eq!(all, text, "naming every state is the default");
    assert!(
        prov.contains(r#""states":["detected","forced","filled","absent","na"]"#),
        "{prov}"
    );
    assert_eq!(text, browser(None));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_narrower_list_makes_the_other_cells_missing_and_is_recorded() {
    let d = dir("narrow");
    let (all, _) = run(&d, "{}");
    let (text, prov) = run(&d, r#"{"states":"detected,absent"}"#);
    assert_ne!(text, all, "the filled cells no longer count");
    assert!(prov.contains(r#""states":["detected","absent"]"#), "{prov}");
    assert!(
        prov.contains(r#""states":"detected,absent""#),
        "the parameter is in params: {prov}"
    );
    assert_eq!(text, browser(Some("detected,absent")));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_word_that_is_not_a_state_fails_the_step() {
    let d = dir("bad");
    let (_, prov) = run(&d, r#"{"states":"detected,present"}"#);
    assert!(prov.contains("error.stats.param"), "{prov}");
    let _ = std::fs::remove_dir_all(&d);
}
