//! The TP study template (`docs/recipes/tp-study.mzflow.json`, `docs/agenti/recipes.md`) on the synthetic unit-resolution series of the kinetic chain:
//! A direct table, B kinetic class column, C hypotheses with their link, the union with the origin of each target, the targets measured and their kinetics,
//! and the three pillars of each linked row.
//! The plan runs with `flow run`; the outputs of its steps are the bytes of the stand-alone routes, and the recipe cites only what exists.

use std::path::Path;

use mzlab_core::json::Value;

use super::kinetic::{roles, to_mzml};
use super::kinetic_series::series;
use super::{dir, s, Chain};

const PLAN: &str = include_str!("../../../docs/recipes/tp-study.mzflow.json");
const PARENT: &str = include_str!("../../../docs/recipes/kinetic-lr.parent.json");
const RECIPE: &str = include_str!("../../../docs/agenti/recipes.md");

/// The ids of the instances of the plan, in order.
fn ids() -> Vec<String> {
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    let steps = plan["steps"].as_array().unwrap();
    steps
        .iter()
        .map(|x| x["id"].as_str().unwrap().to_string())
        .collect()
}

fn json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

#[test]
fn tp_study_template() {
    let d = dir("wf_tp");
    let (_, vendor) = series(&d);
    let (mzml, run) = (d.join("mzml"), d.join("run"));
    let mut c = Chain::new();
    let converted = to_mzml(&mut c, &vendor, &mzml);
    roles(&mut c, &converted, &mzml);
    std::fs::write(mzml.join("parent.json"), PARENT).unwrap();
    let plan = d.join("tp-study.mzflow.json");
    std::fs::write(&plan, PLAN).unwrap();
    let check = c.json(&["flow", "check", s(&plan), "--json"], "flowcheck/1");
    assert_eq!(check.get("valid").and_then(Value::bool), Some(true));
    let base = [
        "flow",
        "run",
        s(&plan),
        "--in",
        s(&mzml),
        "--out",
        s(&run),
        "--json",
        // the unit-profile levels as the user's own values: this series is too small to measure and its weak products sit under a measured height
        "--set",
        "det.floor=3000",
        "--set",
        "det.min_height=7000",
        "--set",
        "gap.floor=3000",
    ];
    let mut dry = base.to_vec();
    dry.push("--dry-run");
    c.json(&dry, "flowdry/1");
    let done = c.json(&base, "flowrun/1");
    assert_eq!(done.get("code").and_then(Value::f64), Some(0.0));
    c.done(7);
    block_a_and_b(&run);
    block_c(&run);
    union_and_kinetics(&run);
    pillars(&run);
    polarity_of_the_suspects(&run);
    stand_alone_routes_give_the_bytes(&d, &mzml, &run);
    let _ = std::fs::remove_dir_all(&d);
}

/// A: one aligned table; B: a kinetic class for every row (no row is removed), per condition, from the roles of the sample list.
fn block_a_and_b(run: &Path) {
    let cls = json(&run.join("cls.json"));
    assert_eq!(cls["schema"], "kinetic-class/1");
    let rows = cls["table"]["rows"].as_u64().unwrap();
    assert!(rows > 3, "the aligned table has rows: {cls}");
    let list = cls["rows"].as_array().unwrap();
    assert_eq!(list.len() as u64, rows, "the class column keeps every row");
    let classes = ["bell", "rising", "decreasing", "background"];
    assert!(
        list.iter()
            .all(|r| classes.contains(&r["class"].as_str().unwrap())),
        "{cls}"
    );
    let sum = |counts: &serde_json::Value| -> u64 {
        classes.iter().map(|k| counts[*k].as_u64().unwrap()).sum()
    };
    assert_eq!(
        sum(&cls["counts"]),
        rows,
        "the counts add up to the rows: {cls}"
    );
    let conds: Vec<&str> = cls["conditions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            assert_eq!(sum(&c["counts"]), rows, "every row in every condition: {c}");
            assert_eq!(c["t0"][0], "t0", "{c}");
            assert_eq!(c["blank"][0], "Blank_01", "{c}");
            c["name"].as_str().unwrap()
        })
        .collect();
    assert_eq!(conds, ["Fe", "Cu"], "one class per condition");
    // the classes of the synthetic series: rows that decay, one that rises, the rest background
    assert_eq!(
        cls["counts"].to_string(),
        r#"{"background":13,"bell":0,"decreasing":3,"rising":1}"#
    );
}

/// C: the hypotheses of the parent, their link to the table, the filter that keeps a view, the LR dig with the parent's rate per condition.
fn block_c(run: &Path) {
    for f in [
        "gen.json",
        "flt.json",
        "lnk.mzfeat",
        "sus.mzfeat",
        "dig.json",
    ] {
        assert!(run.join(f).exists(), "{f} is written");
    }
    let dig = json(&run.join("dig.json"));
    let ids: Vec<&str> = dig["groups"]["conditions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["Fe", "Cu"], "one run digs every condition");
}

/// The union with its origin column, the targets measured in every file and the first-order kinetics of the targets.
fn union_and_kinetics(run: &Path) {
    let csv = String::from_utf8(bytes(&run.join("uni.csv"))).unwrap();
    assert!(
        csv.starts_with("id,mz,rt_min,rt_max,polarity,role,origin\n"),
        "{csv}"
    );
    let doc = json(&run.join("uni.union.json"));
    let n = doc["counts"]["targets"].as_u64().unwrap();
    assert_eq!(csv.lines().count() as u64, n + 1, "one line per target");
    // A (the measured table) and C (the suspects of `sus`) both reach the list: the origin names the series each target came from
    let origins: std::collections::BTreeSet<&str> = csv
        .lines()
        .skip(1)
        .map(|l| l.rsplit(',').next().unwrap())
        .collect();
    assert!(origins.contains("gap.mzfeat"), "A targets: {origins:?}");
    assert!(origins.contains("sus.mzfeat"), "C targets: {origins:?}");
    assert!(origins
        .iter()
        .all(|o| o.split('+').all(|s| s == "gap.mzfeat" || s == "sus.mzfeat")));
    let qt = String::from_utf8(bytes(&run.join("qt.csv"))).unwrap();
    assert_eq!(
        qt.lines().count() as u64,
        8 * n + 1,
        "a row per file and target"
    );
    let kin = json(&run.join("kin.json"));
    assert_eq!(kin["format"], "kinetics-series/1");
    assert!(!kin["fits"].as_array().unwrap().is_empty(), "{kin}");
}

/// The polarity of the C suspects reaches the union only when it differs from the A table's (`union::series_signs`): the template is one polarity, so
/// its union has no polarity of its own; the same suspects from a negative registry beside A stay apart with their sign, and the choice is logged.
fn polarity_of_the_suspects(run: &Path) {
    use mzlab_feat::union::{table_polarity, union_text};
    let (gap, sus) = (
        bytes(&run.join("gap.mzfeat")),
        bytes(&run.join("sus.mzfeat")),
    );
    // A (detected with no polarity set) says none, C says the registry's: no column, nothing logged
    assert_eq!(
        (table_polarity(&gap).unwrap(), table_polarity(&sus).unwrap()),
        (0, 1)
    );
    let doc = String::from_utf8(bytes(&run.join("uni.union.json"))).unwrap();
    assert!(
        !doc.contains("polarity_from_table"),
        "one polarity: nothing logged"
    );
    let csv = String::from_utf8(bytes(&run.join("uni.csv"))).unwrap();
    assert!(
        csv.lines().skip(1).all(|l| l.split(',').nth(4) == Some("")),
        "{csv}"
    );
    // the suspects of the same registry in negative mode beside A and C: C and its negative twin carry their sign, A stays every scan
    let registry = String::from_utf8(bytes(&run.join("gen.json"))).unwrap();
    assert!(
        registry.contains("\"polarity\":1,"),
        "the template's registry is positive"
    );
    let neg = registry.replacen("\"polarity\":1,", "\"polarity\":-1,", 1);
    let neg = mzlab_feat::flow_suspects::suspects_table(&[], neg.as_bytes()).unwrap();
    let origin = vec![("origin".to_string(), Value::Str("on".into()))];
    let three = [
        ("gap.mzfeat", gap),
        ("sus.mzfeat", sus),
        ("neg.mzfeat", neg),
    ];
    let three: Vec<(String, Vec<u8>)> = three.into_iter().map(|(n, b)| (n.into(), b)).collect();
    let m = union_text(&origin, &three).unwrap();
    for line in m.csv.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let want = match *f.last().unwrap() {
            "gap.mzfeat" => "",
            "sus.mzfeat" => "+",
            "neg.mzfeat" => "-",
            o => panic!("a target of one series only: {o}"),
        };
        assert_eq!(f[4], want, "{line}");
    }
    let doc: serde_json::Value = serde_json::from_str(&m.doc).unwrap();
    let logged: Vec<(&str, &str)> = doc["choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["what"] == "polarity_from_table")
        .map(|c| (c["series"].as_str().unwrap(), c["value"].as_str().unwrap()))
        .collect();
    assert_eq!(
        logged,
        [("gap.mzfeat", ""), ("sus.mzfeat", "+"), ("neg.mzfeat", "-")]
    );
}

/// The last step: one row per row `tp.link` interpreted, three pillars each, and counts that add up (by pillar and by number of supports).
fn pillars(run: &Path) {
    let pil = json(&run.join("pil.json"));
    assert_eq!(pil["schema"], "pillars/1");
    let rows = pil["rows"].as_array().unwrap();
    let n = rows.len() as u64;
    assert!(n >= 1, "the link interpreted rows: {pil}");
    assert_eq!(
        pil["table"]["interpreted"].as_u64(),
        Some(n),
        "no row removed"
    );
    let by: Vec<u64> = pil["counts"]["by_supports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap())
        .collect();
    assert_eq!(by.len(), 4);
    assert_eq!(by.iter().sum::<u64>(), n, "{}", pil["counts"]);
    for (k, want) in by.iter().enumerate() {
        let got = rows
            .iter()
            .filter(|r| r["n_supports"].as_u64() == Some(k as u64))
            .count() as u64;
        assert_eq!(got, *want, "rows with {k} supporting pillars");
    }
    for p in ["ms2", "rt", "kinetics"] {
        let c = &pil["counts"]["by_pillar"][p];
        let signs = ["supports", "against", "no_data"];
        let total: u64 = signs.iter().map(|s| c[*s].as_u64().unwrap()).sum();
        assert_eq!(total, n, "{p}: {c}");
        for sgn in signs {
            let got = rows.iter().filter(|r| r[p]["sign"] == sgn).count() as u64;
            assert_eq!(c[sgn].as_u64(), Some(got), "{p} {sgn}");
        }
    }
    // the synthetic series has no MS2 scans and its products match no RT rule: those two pillars have no data, the kinetics decide
    assert_eq!(
        pil["counts"].to_string(),
        r#"{"by_pillar":{"kinetics":{"against":3,"no_data":0,"supports":1},"ms2":{"against":0,"no_data":4,"supports":0},"rt":{"against":0,"no_data":4,"supports":0}},"by_supports":[3,1,0,0]}"#
    );
}

/// The plan's `qt` and its log are the bytes of `quant targets` run alone (`table.kinetic_class` and `tp.pillars` have no command of their own: `flow run` is their route).
fn stand_alone_routes_give_the_bytes(d: &Path, mzml: &Path, run: &Path) {
    let alone = |args: &[&str]| {
        let a: Vec<String> = args.iter().map(|x| x.to_string()).collect();
        let o = crate::execute(&a);
        assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
        o.stdout
    };
    let (out, log) = (d.join("alone.csv"), d.join("alone.log.json"));
    let targets = run.join("uni.csv");
    let mut a = vec![
        "quant",
        "targets",
        "--targets",
        s(&targets),
        "--offset",
        "auto",
        "--blank-pattern",
        "blank*",
        "--out",
        s(&out),
        "--log",
        s(&log),
    ];
    let files: Vec<String> = super::kinetic_series::FILES
        .iter()
        .map(|f| s(&mzml.join(format!("{}.mzML", f.0))).to_string())
        .collect();
    a.extend(files.iter().map(String::as_str));
    alone(&a);
    assert_eq!(
        bytes(&out),
        bytes(&run.join("qt.csv")),
        "quant targets = qt"
    );
    assert_eq!(bytes(&log), bytes(&run.join("qt.log.json")), "log = qt log");
}

/// Every step of the template is named in the recipe and exists in the binary; the recipe's `--set` keys name instances of this plan.
#[test]
fn the_tp_recipe_names_its_steps() {
    let section = RECIPE
        .split("## TP study")
        .nth(1)
        .expect("recipes.md has the TP study section");
    let section = section.split("\n## ").next().unwrap();
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    for st in plan["steps"].as_array().unwrap() {
        let step = st["step"].as_str().unwrap();
        assert!(section.contains(step), "the TP study section names {step}");
        let o = crate::execute(&[
            "flow".into(),
            "steps".into(),
            "--json".into(),
            "--id".into(),
            step.into(),
        ]);
        assert_eq!(o.code, 0, "{step}: {}", o.stderr);
    }
    assert!(ids().len() >= 10, "{:?}", ids());
}
