//! `tp.suspects` on a synthetic registry (invented formulas and masses): one row per hypothesis in the order of the row ids, the RT window from `rt_ref`,
//! the parent RT or the whole run, and the table read by `features.union` beside a measured one with the origin of each target.

use mzlab_core::json::{parse, Value};
use mzlab_feat::flow_suspects::suspects_table;
use mzlab_feat::store::read_table;
use mzlab_feat::union::{series_csv, union_text};

const REGISTRY: &str = r#"{"format":"hypotheses/3","rules_version":1,"polarity":1,"tried":3,"found":0,"suspects_cut":0,"hypotheses":[
{"id":1,"sources":["rule"],"label":"+O","formula":"C9H9NO2","mass":163.0633,"mz":164.0706,"adduct":"[M+H]+","steps":1,"level":3,"rt_ref":null,"alternatives":[],"outcome":"not_searched"},
{"id":2,"sources":["rule","family"],"label":"-H2","formula":"C9H7NO","mass":145.0528,"mz":146.0601,"adduct":"[M+H]+","steps":1,"level":3,"rt_ref":5.5,"alternatives":[],"outcome":"not_searched"},
{"id":3,"sources":["imported"],"label":"x","formula":"C8H9NO","mass":135.0684,"mz":136.0757,"adduct":"[M+H]+","steps":1,"level":3,"rt_ref":null,"alternatives":[],"outcome":"not_searched"}]}"#;

fn params(s: &str) -> Vec<(String, Value)> {
    match parse(s.as_bytes()).unwrap() {
        Value::Obj(o) => o,
        _ => unreachable!(),
    }
}

#[test]
fn one_row_per_hypothesis_with_the_window_of_its_source() {
    let bytes = suspects_table(&params(r#"{"rt":4.0,"rt_win":0.5}"#), REGISTRY.as_bytes()).unwrap();
    let csv = series_csv(&bytes).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 4, "{csv}");
    // by m/z: 136.0757 (parent RT), 146.0601 (own rt_ref), 164.0706 (parent RT)
    assert_eq!(lines[1], "1,136.0757,4,3.5,4.5");
    assert_eq!(lines[2], "2,146.0601,5.5,5,6");
    assert_eq!(lines[3], "3,164.0706,4,3.5,4.5");
    let (t, meta) = read_table(&bytes).unwrap();
    assert_eq!((t.len(), t.n_files), (3, 0));
    assert_eq!(t.ident.src, vec![8 << 1, (1 | 4) << 1, 1 << 1]);
    assert!(meta
        .get("recipe")
        .and_then(Value::str)
        .unwrap()
        .contains("\"window\":\"rt_ref\""));
}

#[test]
fn an_unknown_parent_rt_gives_the_whole_run() {
    let bytes = suspects_table(&params(r#"{"rt_end":30}"#), REGISTRY.as_bytes()).unwrap();
    let csv = series_csv(&bytes).unwrap();
    assert!(csv.contains("1,136.0757,15,0,30\n"), "{csv}");
}

#[test]
fn the_same_input_gives_the_same_bytes_and_bad_input_is_refused() {
    let p = params("{}");
    assert_eq!(
        suspects_table(&p, REGISTRY.as_bytes()).unwrap(),
        suspects_table(&p, REGISTRY.as_bytes()).unwrap()
    );
    let key = |r: Result<Vec<u8>, mzlab_core::error::Error>| r.unwrap_err().key.to_string();
    assert_eq!(
        key(suspects_table(&p, b"{\"format\":\"hypotheses/9\"}")),
        "err.suspects.registry"
    );
    assert_eq!(
        key(suspects_table(
            &p,
            b"{\"format\":\"hypotheses/3\",\"hypotheses\":[]}"
        )),
        "err.suspects.empty"
    );
    assert_eq!(
        key(suspects_table(&params(r#"{"rt":-1}"#), REGISTRY.as_bytes())),
        "err.suspects.param"
    );
}

#[test]
fn the_union_names_the_series_of_each_target() {
    let sus = suspects_table(&params(r#"{"rt":4.0,"rt_win":0.5}"#), REGISTRY.as_bytes()).unwrap();
    let direct =
        suspects_table(&params(r#"{"rt":4.0,"rt_win":0.5}"#), REGISTRY.as_bytes()).unwrap();
    let m = union_text(
        &params(r#"{"origin":"on"}"#),
        &[("gap.mzfeat".into(), direct), ("sus.mzfeat".into(), sus)],
    )
    .unwrap();
    assert!(m.csv.contains("gap.mzfeat+sus.mzfeat"), "{}", m.csv);
}

#[test]
fn a_polarity_column_only_when_the_tables_differ() {
    use mzlab_feat::union::{series_signs, table_polarity};
    let p = params(r#"{"rt":4.0,"rt_win":0.5}"#);
    let pos = suspects_table(&p, REGISTRY.as_bytes()).unwrap();
    let neg = suspects_table(
        &p,
        REGISTRY
            .replace("\"polarity\":1", "\"polarity\":-1")
            .as_bytes(),
    )
    .unwrap();
    assert_eq!(
        (table_polarity(&pos).unwrap(), table_polarity(&neg).unwrap()),
        (1, -1)
    );
    assert_eq!(series_signs(&[1, 0, 1]), ["", "", ""]);
    assert_eq!(series_signs(&[-1, 0, 1]), ["-", "", "+"]);
    // one polarity: the bytes of before, no polarity choice
    let one = union_text(
        &[],
        &[
            ("a.mzfeat".into(), pos.clone()),
            ("b.mzfeat".into(), pos.clone()),
        ],
    )
    .unwrap();
    assert!(!one.doc.contains("polarity_from_table"), "{}", one.doc);
    assert!(
        one.csv
            .lines()
            .skip(1)
            .all(|l| l.split(',').nth(4) == Some("")),
        "{}",
        one.csv
    );
    // a negative and a positive table: the same m/z stay two targets, each with its polarity, and the choice of each table is logged
    let two = union_text(
        &[],
        &[("neg.mzfeat".into(), neg), ("pos.mzfeat".into(), pos)],
    )
    .unwrap();
    let signs: Vec<&str> = two
        .csv
        .lines()
        .skip(1)
        .map(|l| l.split(',').nth(4).unwrap())
        .collect();
    assert_eq!(signs, ["-", "-", "-", "+", "+", "+"], "{}", two.csv);
    let v = parse(two.doc.as_bytes()).unwrap();
    let logged: Vec<(String, String)> = v
        .get("choices")
        .map(Value::arr)
        .unwrap()
        .iter()
        .filter(|c| c.get("what").and_then(Value::str) == Some("polarity_from_table"))
        .map(|c| {
            let s = |k| c.get(k).and_then(Value::str).unwrap().to_string();
            (s("series"), s("value"))
        })
        .collect();
    assert_eq!(
        logged,
        [
            ("neg.mzfeat".into(), "-".into()),
            ("pos.mzfeat".into(), "+".into())
        ]
    );
}
