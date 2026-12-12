//! Tables a view of the page opened from a file (a Flow result, a `.mzfeat` from disk, the phone viewer) and not built by a step of mzFinder in this app.
//! `feat/table` `hold` keeps them by SHA-256, so the `feat/table` calls that name that SHA-256 read them as they read the table of the last step; without it
//! the table of a Flow run was never in the app and every view of it answered `error.featState`. Only the latest `HELD` are kept (memory).

use mzlab_core::json::Out;
use mzlab_core::{Error, Result};
use mzlab_feat::store::Slice;
use serde_json::Value;

use crate::feat::{sha_hex, FeatState};
use crate::rpc::{text, Answer};

/// How many tables opened by the page the app keeps besides the table of the last step.
pub(crate) const HELD: usize = 2;

/// The tables of `hold`, the latest first, each with its SHA-256.
#[derive(Default)]
pub struct Held(Vec<(String, Vec<u8>)>);

impl Held {
    fn get(&self, sha: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|(s, _)| s == sha)
            .map(|(_, b)| b.as_slice())
    }

    fn put(&mut self, sha: String, bytes: Vec<u8>) {
        self.0.retain(|(s, _)| *s != sha);
        self.0.insert(0, (sha, bytes));
        self.0.truncate(HELD);
    }
}

/// The table a `feat/table` call means and its SHA-256 when known: with no `want` the table of the last step (as before `hold`), else the one with that SHA-256,
/// the step's or a held one; none is `error.featState` (another step replaced it, or the app was started again).
pub(crate) fn pick<'a>(
    step: Option<&'a [u8]>,
    held: &'a Held,
    want: &str,
) -> Result<(&'a [u8], Option<String>)> {
    if want.is_empty() {
        return step
            .map(|t| (t, None))
            .ok_or_else(|| Error::new("error.featState"));
    }
    if let Some(t) = step.filter(|t| sha_hex(t) == want) {
        return Ok((t, Some(want.to_string())));
    }
    held.get(want)
        .map(|t| (t, Some(want.to_string())))
        .ok_or_else(|| Error::new("error.featState"))
}

/// The table of the step becomes `new` (`feat/interp/build`: the same table with the interpretation block). The one it replaces is held, so the calls that
/// still name it (the row traces and the MS2 export of the view, which name the table the view opened) keep reading it instead of `error.featState`.
pub(crate) fn replace_step(g: &mut FeatState, new: Vec<u8>) {
    if let Some(old) = g.table.replace(new) {
        g.held.put(sha_hex(&old), old);
    }
}

/// The SHA-256 a report or an export names: the table's file the page gives (`table_sha256`, as the site does), not the table with the interpretation
/// block the app reads after `feat/interp/build`; else the table read.
pub(crate) fn provenance(file: &str, read: Option<String>, table: &[u8]) -> String {
    Some(file.to_string())
        .filter(|x| !x.is_empty())
        .or(read)
        .unwrap_or_else(|| sha_hex(table))
}

/// `feat/table` `hold` (`sha256`, optional `base64` = the bytes of the `.mzfeat`): `{"held":true}` when the app has that table (the step's, or held before),
/// `{"held":false}` when it has not and no bytes came; bytes whose SHA-256 is not `sha256` are `error.badTable`.
pub(crate) fn hold(g: &mut FeatState, p: &Value) -> Result<Answer> {
    let want = p["sha256"].as_str().unwrap_or("");
    let has = !want.is_empty() && pick(g.table.as_deref(), &g.held, want).is_ok();
    let held = match p["base64"].as_str() {
        Some(b64) if !has => {
            let bytes = crate::flow_stage::from_base64(b64)
                .filter(|b| sha_hex(b) == want)
                .ok_or_else(|| Error::new("error.badTable"))?;
            // Before inserting C, move the active table A ahead of the previous comparison B.
            if let Some(keep) = p["keep_sha256"].as_str() {
                if let Some(i) = g.held.0.iter().position(|(sha, _)| sha == keep) {
                    g.held.0[..=i].rotate_right(1);
                }
            }
            g.held.put(want.to_string(), bytes);
            true
        }
        _ => has,
    };
    let mut o = Out::default();
    o.raw("{\"held\":")
        .raw(if held { "true" } else { "false" })
        .raw("}");
    text(o.0)
}

/// `feat/table` `diff`: the `tablediff/1` (or its CSV with `csv`) of table A (the one `sha256` names) against table B (`other_sha256`, the step's or held;
/// the page holds it first); `params` and `samples` are JSON texts, empty = none. The bytes of `mzlab-cli table diff` and of `table_diff` of the `.wasm`.
pub(crate) fn diff(a: &[u8], step: Option<&[u8]>, held: &Held, p: &Value) -> Result<String> {
    let s = |k: &str| p[k].as_str().unwrap_or("");
    let want = s("other_sha256");
    if want.is_empty() {
        return Err(Error::new("error.featState"));
    }
    let (b, _) = pick(step, held, want)?;
    mzlab_feat::tablediff::table_diff(
        (&mut Slice(a), a.len() as u64),
        (&mut Slice(b), b.len() as u64),
        s("params"),
        s("samples").as_bytes(),
        p["csv"].as_bool().unwrap_or(false),
    )
}

#[cfg(test)]
#[path = "feat_tablediff_tests.rs"]
mod tablediff_tests;

#[cfg(test)]
#[path = "feat_held_tests.rs"]
mod tests;
