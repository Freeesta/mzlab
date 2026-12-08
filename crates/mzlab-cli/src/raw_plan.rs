//! `raw-plan/1`: the plan document of the `raw` commands that read a peak or a spectrum (`--dry-run`): the resolved query and each file with its size
//! and cache status; no scan is read. Also `--set`, which those commands read the same way.
use std::path::PathBuf;

use mzlab_core::error::Error;

use crate::extract::{jstr, Parsed};
use crate::raw_cmd::name_of;
use crate::Outcome;

/// The `files` members of a plan, joined by commas: each file with its size and cache status.
pub(crate) fn file_rows(p: &Parsed, files: &[PathBuf]) -> Result<String, Outcome> {
    let dir = crate::idx_cache::dir();
    let mut rows = Vec::new();
    for f in files {
        let label = match p.sample(f) {
            Ok(s) => s.map_or(String::new(), |id| format!("{}@{id}", name_of(f))),
            Err(m) => return Err(Outcome::fail(&m)),
        };
        let cache = match &dir {
            None => "none".to_string(),
            Some(d) => match crate::idx_cache::peek(d, f, &label) {
                Ok((st, _, _)) => st.to_string(),
                Err(e) => return Err(crate::sample_select::fail(&e)),
            },
        };
        let size = std::fs::metadata(f).ok().map(|m| m.len());
        rows.push(format!(
            "{{\"file\":{},\"size_bytes\":{},\"cache\":\"{cache}\"}}",
            jstr(&name_of(f)),
            size.map_or("null".into(), |n| n.to_string())
        ));
    }
    Ok(rows.join(","))
}

/// The plan document of any `raw` command: `params` (JSON) as the query, the files with their size and cache status.
pub(crate) fn plan_of(p: &Parsed, files: &[PathBuf], command: &str, params: &str) -> Outcome {
    let rows = match file_rows(p, files) {
        Ok(r) => r,
        Err(o) => return o,
    };
    let text = format!(
        "{{\"schema\":\"raw-plan/1\",\"command\":\"{command}\",\"query\":{params},\"files\":[{rows}]}}\n"
    );
    crate::emit(text, &p.out())
}

/// `--set a=1,b=2` (repeatable) as pairs after those of `first` (the flags of the command that stand for a name), a later value of a name
/// replacing the earlier; a name outside `names` is refused with the error `key`.
pub(crate) fn set_of(
    p: &Parsed,
    key: &'static str,
    names: &[&str],
    first: Vec<(String, String)>,
) -> Result<Vec<(String, String)>, Error> {
    let mut out = first;
    for v in p.all("--set") {
        for item in v.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (k, val) = item
                .split_once('=')
                .filter(|(k, _)| names.contains(k))
                .ok_or_else(|| {
                    Error::new(key)
                        .with("item", item)
                        .with("names", names.join(", "))
                })?;
            out.retain(|(n, _)| n != k);
            out.push((k.to_string(), val.to_string()));
        }
    }
    Ok(out)
}
