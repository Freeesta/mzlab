//! `table.trend@1` in a plan (its CLI route: `flow run`): a `.mzfeat` written by the real store on invented rows, a samples file and an annot/1 give the same bytes as
//! the engine called by hand (the text the browser module writes), a given weight reaches the engine, and a table with one time fails with the key of the engine.

use std::path::Path;

use mzlab_core::json::{parse, Value};
use mzlab_core::samples::{to_json, Sample};
use mzlab_feat::flow_trend::trend_text;
use mzlab_feat::recipe::Recipe;
use mzlab_feat::store::{write_table, Origin};
use mzlab_feat::table::{Aligned, CELL_ABSENT, CELL_DETECTED};

/// name, kind, series, time in minutes
const FILES: [(&str, &str, &str, Option<f64>); 6] = [
    ("T0", "t0", "", Some(0.0)),
    ("BLK", "blank", "", None),
    ("A_10", "sample", "A", Some(10.0)),
    ("A_30", "sample", "A", Some(30.0)),
    ("A_60", "sample", "A", Some(60.0)),
    ("A_120", "sample", "A", Some(120.0)),
];

/// Areas in the order of `FILES`: one that rises, one that falls, one that stays flat.
const ROWS: [[f64; 6]; 3] = [
    [1e3, 1e2, 1e4, 1e5, 4e5, 9e5],
    [8e5, 1e2, 6e5, 2e5, 5e4, 1e4],
    [5e5, 1e2, 5e5, 5e5, 5e5, 5e5],
];

const LEVELS: &str = r#"{"format":"annot/1","rows":[{"id":"2","level":"1","why":"invented"}]}"#;

fn table() -> Vec<u8> {
    let mut t = Aligned::with_capacity(FILES.len(), ROWS.len());
    for (i, areas) in ROWS.iter().enumerate() {
        t.mz.push(250.0 + i as f64);
        t.rt.push(4.0 + i as f64 * 0.2);
        for &a in areas {
            t.area.push(a);
            t.height.push((a / 10.0) as f32);
            t.apex_rt.push(4.0);
            t.width.push(0.1);
            t.state
                .push(if a > 0.0 { CELL_DETECTED } else { CELL_ABSENT });
        }
    }
    let inputs = FILES
        .iter()
        .map(|f| (f.0.to_string(), String::new()))
        .collect();
    write_table(
        &t,
        &Recipe::default(),
        &Origin {
            inputs,
            ..Origin::default()
        },
    )
}

fn samples(files: &[(&str, &str, &str, Option<f64>)]) -> Vec<u8> {
    let all: Vec<Sample> = files
        .iter()
        .enumerate()
        .map(|(i, (name, kind, series, time))| {
            let mut s = Sample::new(name, "", i as u32 + 1);
            s.kind = kind.to_string();
            s.series = series.to_string();
            s.set_time(*time, "min");
            s
        })
        .collect();
    to_json(&all).into_bytes()
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab_cli_trend_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("work")).unwrap();
    std::fs::write(d.join("table.mzfeat"), table()).unwrap();
    std::fs::write(d.join("samples.json"), samples(&FILES)).unwrap();
    std::fs::write(d.join("levels.json"), LEVELS).unwrap();
    d
}

fn plan(params: &str) -> String {
    format!(
        r#"{{"format":"mzflow/2","inputs":[{{"name":"table.mzfeat","type":"table"}},{{"name":"samples.json","type":"samples"}},{{"name":"levels.json","type":"annot"}}],"steps":[
        {{"id":"t","step":"table.trend@1","in":{{"table":"file:table.mzfeat","samples":"file:samples.json","levels":"file:levels.json"}},"params":{params}}}]}}"#
    )
}

fn run(d: &Path, params: &str) -> String {
    let (run, prov) =
        crate::flow::run_plan(plan(params).as_bytes(), d, &d.join("work"), 1, None).unwrap();
    assert!(
        run.skipped.is_empty() && !prov.contains("\"error\""),
        "{prov}"
    );
    std::fs::read_to_string(d.join("work").join("t.json")).unwrap()
}

fn by_hand(params: &[(String, Value)]) -> String {
    trend_text(
        params,
        "table.mzfeat",
        &table(),
        Some(&samples(&FILES)),
        Some(LEVELS.as_bytes()),
    )
    .unwrap()
}

#[test]
fn the_plan_gives_the_engine_text_and_the_same_bytes_twice() {
    let d = dir("default");
    let got = run(&d, "{}");
    assert_eq!(got, by_hand(&[]));
    assert_eq!(got, run(&d, "{}"));
    let doc = parse(got.as_bytes()).unwrap();
    assert_eq!(doc.get("schema").and_then(Value::str), Some("trend/1"));
    let rows = doc.get("rows").unwrap().arr();
    let dirs: Vec<&str> = rows
        .iter()
        .map(|r| r.get("direction").and_then(Value::str).unwrap())
        .collect();
    assert_eq!(dirs, ["rising", "falling", "flat"]);
    assert_eq!(rows[1].get("level").and_then(Value::str), Some("1"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_given_weight_reaches_the_engine() {
    let d = dir("weight");
    let got = run(&d, r#"{"w_level":0}"#);
    assert_eq!(got, by_hand(&[("w_level".to_string(), Value::Num(0.0))]));
    assert_ne!(got, by_hand(&[]));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_table_with_one_time_fails_with_the_key_of_the_engine() {
    let d = dir("one");
    let one: Vec<_> = FILES
        .iter()
        .map(|f| {
            if f.2 == "A" {
                (f.0, "blank", "", None)
            } else {
                *f
            }
        })
        .collect();
    std::fs::write(d.join("samples.json"), samples(&one)).unwrap();
    let r = crate::flow::run_plan(plan("{}").as_bytes(), &d, &d.join("work"), 1, None);
    let text = match r {
        Ok((_, prov)) => prov,
        Err(e) => format!("{e:?} {}", e.key),
    };
    assert!(text.contains("err.trend.points"), "{text}");
    let _ = std::fs::remove_dir_all(&d);
}
