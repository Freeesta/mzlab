//! The two string forms of the whole `commands --json` listing (`commands/2`): `exit_codes` as one string of digits (`exit_codes_note`) and a `stdout`
//! that is only a schema or only a format as that string (`stdout_note`). `stdout_of` and `exits_of` put the full forms back, and the result is the
//! `stdout` and `exit_codes` of `commands --json PATH`.

use crate::cmd::entries;
use crate::execute;
use serde_json::{json, Value};

/// The `stdout` object of a command of the whole listing: a string is a schema when it has a `/`, else a format; a missing one is `{}` (json, no schema).
pub(crate) fn stdout_of(c: &Value) -> Value {
    match c.get("stdout") {
        Some(Value::String(s)) if s.contains('/') => json!({ "schema": s }),
        Some(Value::String(s)) => json!({ "format": s }),
        Some(v) => v.clone(),
        None => json!({}),
    }
}

/// The `exit_codes` array of a command of the whole listing (`None` when it leaves them to the derived rule): one code per digit.
pub(crate) fn exits_of(c: &Value) -> Option<Value> {
    let s = c.get("exit_codes")?.as_str().expect("a string of digits");
    let codes: Vec<u32> = s.chars().map(|d| d.to_digit(10).unwrap()).collect();
    Some(json!(codes))
}

fn run(args: &[&str]) -> Value {
    let o = execute(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
    serde_json::from_slice(&o.stdout).unwrap()
}

/// Nothing is lost, only written shorter: the strings put back are the full listing's members (`format` json aside, said by `stdout_note`), and a
/// stdout string stands only for a lone schema or format.
#[test]
fn the_strings_of_the_whole_listing_put_back_are_the_full_members() {
    let doc = run(&["commands", "--json"]);
    let (mut strings, mut codes) = (0, 0);
    for (e, c) in entries().zip(doc["commands"].as_array().unwrap()) {
        let mut path = vec!["commands", "--json"];
        path.extend(e.name.split(' '));
        let full = run(&path);
        let whole = full["commands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["path"] == e.name)
            .unwrap();
        let mut want = whole["stdout"].as_object().unwrap().clone();
        let got = stdout_of(c);
        if got.get("format").is_none() {
            want.remove("format");
        }
        assert_eq!(got, Value::Object(want), "{}", e.name);
        if c["stdout"].is_string() {
            strings += 1;
            assert_eq!(got.as_object().unwrap().len(), 1, "{}", e.name);
        }
        if let Some(v) = exits_of(c) {
            codes += 1;
            assert_eq!(v, whole["exit_codes"], "{}", e.name);
        }
        assert!(whole["exit_codes"].is_array(), "{}", e.name);
    }
    assert!(
        strings > 10 && codes > 10,
        "{strings} stdout strings, {codes} code strings"
    );
}
