//! `table.stats@1` in a plan: a `.mzfeat` written by the real store on invented areas (a blank, a reference of three files, a treatment of three) with
//! its samples (`samples/1`) and design gives the `stat/1` of the engine called by hand and of its JSON entry (`stats_json`).

use std::path::Path;

use mzlab_core::design::{self, Condition, Design, DesignComparison};
use mzlab_core::samples::{self as core_samples, Sample};
use mzlab_feat::recipe::Recipe;
use mzlab_feat::stat::{compare, stats_json, write_stats, Layout, StatsOpts};
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};

pub(crate) const NAMES: [&str; 7] = [
    "blank.mzML",
    "ref_1.mzML",
    "ref_2.mzML",
    "ref_3.mzML",
    "trt_1.mzML",
    "trt_2.mzML",
    "trt_3.mzML",
];

/// Areas of the features over the seven files: a few up in the treatment, one equal, one only in the blank, one barely detected.
pub(crate) fn rows() -> Vec<Vec<f64>> {
    vec![
        vec![0.0, 1.0e6, 1.1e6, 0.9e6, 4.2e6, 3.9e6, 4.4e6],
        vec![0.0, 2.0e6, 2.2e6, 2.1e6, 2.0e6, 2.3e6, 1.9e6],
        vec![5.0e3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        vec![0.0, 3.0e4, 0.0, 2.0e4, 0.0, 0.0, 0.0],
        vec![0.0, 8.0e5, 7.5e5, 8.5e5, 1.0e5, 1.2e5, 0.9e5],
    ]
}

pub(crate) fn table() -> Vec<u8> {
    table_for(&NAMES)
}

/// The same invented areas under other file names (one per column of `rows`).
pub(crate) fn table_for(names: &[&str]) -> Vec<u8> {
    let rows = rows();
    let mut t = Aligned::with_capacity(names.len(), rows.len());
    for (i, areas) in rows.iter().enumerate() {
        t.mz.push(200.0 + 10.0 * i as f64);
        t.rt.push(5.0 + i as f64);
        for &a in areas {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(5.0);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    let origin = Origin {
        inputs: names
            .iter()
            .map(|n| (n.to_string(), String::new()))
            .collect(),
        ..Origin::default()
    };
    write_table(&t, &Recipe::default(), &origin)
}

pub(crate) fn campioni_2() -> Vec<Sample> {
    NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let mut c = Sample::new(n, &format!("{i:064x}"), i as u32 + 1);
            match i {
                0 => c.kind = "blank".into(),
                1..=3 => c.series = "ref".into(),
                _ => c.series = "trt".into(),
            }
            c
        })
        .collect()
}

pub(crate) fn design() -> Design {
    let condition = |name: &str| Condition {
        name: name.into(),
        replicates: 3,
        levels: Vec::new(),
    };
    Design {
        conditions: vec![condition("ref"), condition("trt")],
        reference: Some("ref".into()),
        comparisons: vec![DesignComparison::VsReference],
        factors: Vec::new(),
        batches: Vec::new(),
    }
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_stats_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    std::fs::write(d.join("table.mzfeat"), table()).unwrap();
    std::fs::write(d.join("design.json"), design::to_json(&design())).unwrap();
    std::fs::write(d.join("samples.json"), core_samples::to_json(&campioni_2())).unwrap();
    d
}

fn run(d: &Path, params: &str) -> String {
    let plan = format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"table.mzfeat","type":"table"}},{{"name":"samples.json","type":"samples"}},{{"name":"design.json","type":"design"}}],"steps":[
        {{"id":"s","step":"table.stats@1","in":{{"table":"file:table.mzfeat","samples":"file:samples.json","design":"file:design.json"}},"params":{params}}}]}}"#
    );
    let (run, prov) = crate::flow::run_plan(plan.as_bytes(), d, &d.join("work"), 1, None).unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    std::fs::read_to_string(d.join("work/s.json")).unwrap()
}

/// The engine called by hand on the same invented areas.
fn engine(pseudo: Option<f64>) -> String {
    let lay = Layout {
        names: vec!["ref".into(), "trt".into()],
        group_of: vec![None, Some(0), Some(0), Some(0), Some(1), Some(1), Some(1)],
        blank: vec![true, false, false, false, false, false, false],
        reference: Some(0),
        left_out: Vec::new(),
    };
    let opts = StatsOpts {
        pseudo,
        ..StatsOpts::default()
    };
    write_stats(&compare(&rows(), &lay, &[(0, 1)], &opts).unwrap(), &lay)
}

#[test]
fn the_plan_gives_the_statistics_of_the_engine() {
    let d = dir("engine");
    let got = run(&d, "{}");
    assert!(got.starts_with("{\"schema\":\"stat/1\""), "{got}");
    assert_eq!(got, engine(None));
    // the JSON entry of the step says the same
    let groups = r#"[null,"ref","ref","ref","trt","trt","trt"]"#;
    let matrix: Vec<String> = rows().iter().map(|r| format!("{r:?}")).collect();
    let input = format!(
        r#"{{"matrix":[{}],"groups":{groups},"blank":[true,false,false,false,false,false,false],"reference":"ref"}}"#,
        matrix.join(",")
    );
    assert_eq!(got, stats_json(input.as_bytes()).unwrap());
    // the same bytes on a second run
    assert_eq!(got, run(&d, "{}"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_pseudocount_parameter_reaches_the_engine() {
    let d = dir("pseudo");
    let got = run(&d, r#"{"pseudocount":500}"#);
    assert_eq!(got, engine(Some(500.0)));
    assert_ne!(got, engine(None));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_design_with_a_condition_that_is_not_there_fails() {
    let d = dir("bad");
    let mut bad = design();
    bad.comparisons = vec![DesignComparison::Pair("ref".into(), "nope".into())];
    std::fs::write(d.join("design.json"), design::to_json(&bad)).unwrap();
    let plan = r#"{"format":"mzflow/2","inputs":[{"name":"table.mzfeat","type":"table"},{"name":"samples.json","type":"samples"},{"name":"design.json","type":"design"}],"steps":[
    {"id":"s","step":"table.stats@1","in":{"table":"file:table.mzfeat","samples":"file:samples.json","design":"file:design.json"}}]}"#;
    let (_, prov) = crate::flow::run_plan(plan.as_bytes(), &d, &d.join("work"), 1, None).unwrap();
    assert!(prov.contains("error.stats.condition"), "{prov}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn browser_stats_text_matches_cli_flow_run_with_heat_orders() {
    let d = dir("parity_order");
    let cli = run(&d, "{}");
    let samples = core_samples::to_json(&campioni_2());
    let design = design::to_json(&design());
    let browser =
        mzlab_feat::flow_stat::stats_text(&[], &table(), samples.as_bytes(), design.as_bytes())
            .unwrap();
    assert_eq!(browser, cli);
    let v: serde_json::Value = serde_json::from_str(&cli).unwrap();
    let row_ord: Vec<u64> = v["heat"]["rowOrder"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap())
        .collect();
    let col_ord: Vec<u64> = v["heat"]["colOrder"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap())
        .collect();
    assert_eq!(row_ord.len(), rows().len());
    assert!((0..rows().len() as u64).all(|i| row_ord.contains(&i)));
    assert_eq!(col_ord.len(), 2);
    assert!((0..2u64).all(|i| col_ord.contains(&i)));
    let _ = std::fs::remove_dir_all(&d);
}

#[path = "flow_stats_states_tests.rs"]
pub(crate) mod states;

/// A design with one condition and no comparison compares nothing: the step stays `ok` and the record carries `warn.stats.nothingCompared`;
/// the design of the other tests (a comparison made) carries no warning.
#[test]
fn a_run_that_compares_nothing_says_so_in_the_record() {
    let d = dir("nothing");
    let one = Design {
        conditions: vec![Condition {
            name: "all".into(),
            replicates: 3,
            levels: Vec::new(),
        }],
        reference: None,
        comparisons: Vec::new(),
        factors: Vec::new(),
        batches: Vec::new(),
    };
    std::fs::write(d.join("design.json"), design::to_json(&one)).unwrap();
    let plan = r#"{"format":"mzflow/2","inputs":[{"name":"table.mzfeat","type":"table"},{"name":"samples.json","type":"samples"},{"name":"design.json","type":"design"}],"steps":[
        {"id":"s","step":"table.stats@1","in":{"table":"file:table.mzfeat","samples":"file:samples.json","design":"file:design.json"}}]}"#;
    let (run, prov) = crate::flow::run_plan(plan.as_bytes(), &d, &d.join("work"), 1, None).unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    assert!(
        prov.contains("\"warnings\":[\"warn.stats.nothingCompared\"]"),
        "{prov}"
    );
    let report = std::fs::read_to_string(d.join("work/s.json")).unwrap();
    assert!(report.contains("\"comparisons\":[]"), "{report}");
    assert_eq!(
        mzlab_feat::flow_stat::stats_warnings(&report),
        ["warn.stats.nothingCompared"]
    );
    // a run with a comparison has none
    assert!(mzlab_feat::flow_stat::stats_warnings(&engine(None)).is_empty());
}
