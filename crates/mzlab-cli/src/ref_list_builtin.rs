//! `mzlab-cli db ref-list --builtin [--list ID]`: the lists of known contaminants that ship with mzLab (`contaminanti.json`, the file the site and the app serve),
//! with source, licence, version and size of each, and the published tables that are only linked. With `--list` the ions of one list.

use mzlab_core::json::{parse, Value};
use mzlab_core::jsonb::{write, Obj};

use crate::Outcome;

const SHIPPED: &[u8] = include_bytes!("../../../mzlab/web/contaminanti.json");

/// `db ref-list --builtin [--list ID] [--out PATH]`.
pub fn command(args: Vec<String>) -> Outcome {
    let (mut which, mut out) = (None, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--builtin" => {}
            "--list" | "--out" => {
                let Some(v) = it.next() else {
                    return Outcome::fail(&format!("{a} needs a value"));
                };
                if a == "--list" {
                    which = Some(v);
                } else {
                    out = Some(std::path::PathBuf::from(v));
                }
            }
            other => return Outcome::fail(&format!("--builtin does not take {other}")),
        }
    }
    match run(which.as_deref()) {
        Ok(t) => crate::emit(t, &out),
        Err(o) => o,
    }
}

/// The JSON text, or the failure (exit 2) for a list that is not there.
pub fn run(list: Option<&str>) -> Result<String, Outcome> {
    let doc = match parse(SHIPPED) {
        Ok(d) => d,
        Err(e) => return Err(Outcome::fail_error(&e)),
    };
    let lists = doc.get("lists").map_or(&[][..], Value::arr);
    let schema = || Obj::new().put("schema", mzlab_core::jsonb::text("reflist-builtin/1"));
    if let Some(id) = list {
        let Some(one) = lists
            .iter()
            .find(|l| l.get("id").and_then(Value::str) == Some(id))
        else {
            let ids: Vec<&str> = lists
                .iter()
                .filter_map(|l| l.get("id").and_then(Value::str))
                .collect();
            return Err(Outcome::fail(&format!(
                "no built-in list {id} (there are: {})",
                ids.join(", ")
            )));
        };
        return Ok(format!(
            "{}\n",
            write(&schema().put("list", one.clone()).done())
        ));
    }
    let pick = |l: &Value, k: &str| l.get(k).cloned().unwrap_or(Value::Null);
    let rows: Vec<Value> = lists
        .iter()
        .map(|l| {
            let info = l.get("info").cloned().unwrap_or(Value::Null);
            let off = |k: &str| l.get(k).and_then(Value::bool) == Some(false);
            Obj::new()
                .put("id", pick(l, "id"))
                .put("name", pick(l, "name"))
                .put("source", pick(l, "source"))
                .put("license", pick(l, "license"))
                .put("version", pick(&info, "version"))
                .put("date", pick(&info, "date"))
                .put("url", pick(&info, "url"))
                .put(
                    "ions",
                    mzlab_core::jsonb::int(l.get("items").map_or(0, |i| i.arr().len()) as i64),
                )
                .put("compounds", pick(&info, "compounds"))
                .b("calibration", !off("calibration") && !off("background"))
                .done()
        })
        .collect();
    let links = doc.get("links").cloned().unwrap_or(Value::Arr(Vec::new()));
    Ok(format!(
        "{}\n",
        write(
            &schema()
                .put("lists", Value::Arr(rows))
                .put("links", links)
                .done()
        )
    ))
}
