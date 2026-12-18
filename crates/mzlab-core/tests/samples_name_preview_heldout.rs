//! `name_preview` against invented file-name conventions labelled by hand (`tests/dati/name_preview_labels.json`, synthetic names, no lab data).
//! Each convention is one batch, as in a table. For every field the reader gives, the value must be the labelled one; a field the labels expect and the
//! reader leaves is an abstention. The counts below are ceilings: they may only go down. `-- --nocapture` prints the report per convention.

use mzlab_core::json::{parse, Value};
use mzlab_core::samples::route_app;
use std::collections::BTreeMap;

/// A field read with a value the labels do not give, or read where the labels expect nothing: must stay at zero.
const FALSE_MAX: u32 = 0;
/// A field the labels expect and the reader does not give: a concentration on a sample that is not a standard (a design choice, 3) and the
/// spaced form `Cal 5 ng/mL` (role and concentration, 2). Lower it when a form is read; never raise it.
const ABSTAIN_MAX: u32 = 5;
/// The fields the table offers as a column (read from at least half of the files) in one convention, role and time apart: never a wall of columns.
const COLUMNS_MAX: usize = 3;

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::str)
}

#[test]
fn the_reader_makes_no_false_assignment_and_the_abstentions_do_not_grow() {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/dati/name_preview_labels.json"
    );
    let labels = parse(&std::fs::read(p).unwrap()).unwrap();
    let (mut ok, mut wrong, mut missed) = (0u32, 0u32, 0u32);
    for c in labels.arr() {
        let conv = s(c, "convention").unwrap();
        let names: Vec<&Value> = c.get("names").unwrap().arr().iter().collect();
        let list: Vec<String> = names
            .iter()
            .map(|n| format!("{:?}", s(n, "name").unwrap()))
            .collect();
        let out = route_app(
            "name_preview",
            &format!("{{\"names\":[{}]}}", list.join(",")),
        )
        .unwrap();
        let answer = parse(out.as_bytes()).unwrap();
        let previews = answer.get("previews").unwrap().arr().to_vec();
        assert_eq!(previews.len(), names.len(), "{conv}");
        let mut cover: BTreeMap<String, usize> = BTreeMap::new();
        let (mut c_ok, mut c_wrong, mut c_missed) = (0, 0, 0);
        for (n, pv) in names.iter().zip(&previews) {
            let want: BTreeMap<String, String> = match n.get("expect") {
                Some(Value::Obj(o)) => o
                    .iter()
                    .map(|(k, v)| (k.clone(), v.str().unwrap().to_string()))
                    .collect(),
                _ => BTreeMap::new(),
            };
            let mut seen = Vec::new();
            for f in pv.get("fields").unwrap().arr() {
                let (field, value) = (s(f, "field").unwrap().to_string(), s(f, "value").unwrap());
                if field != "role" && field != "time" {
                    *cover.entry(field.clone()).or_default() += 1;
                }
                if want.get(&field).map(String::as_str) == Some(value) {
                    c_ok += 1;
                } else {
                    c_wrong += 1;
                    println!(
                        "FALSE   {conv}: {} -> {field}={value}",
                        s(n, "name").unwrap()
                    );
                }
                seen.push(field);
            }
            for k in want.keys().filter(|k| !seen.contains(k)) {
                c_missed += 1;
                println!("ABSTAIN {conv}: {} -> {k}", s(n, "name").unwrap());
            }
        }
        let columns = cover.values().filter(|&&n| n * 2 >= names.len()).count();
        println!("{conv:28} accepted {c_ok:2}  false {c_wrong}  abstained {c_missed}  columns offered {columns}");
        assert!(columns <= COLUMNS_MAX, "{conv}: {columns} columns offered");
        (ok, wrong, missed) = (ok + c_ok, wrong + c_wrong, missed + c_missed);
    }
    println!("TOTAL accepted {ok}  false {wrong}  abstained {missed}");
    assert!(wrong <= FALSE_MAX, "false assignments: {wrong}");
    assert!(missed <= ABSTAIN_MAX, "abstentions: {missed}");
}
