//! The decisions on the rows of the table of the products (`tp.review`): the level and the note of each row, checked with the rules of
//! `LIVELLI.decide` (`mzlab/web/livelli.js`) against the level the interpretation proposes (`proposal.sublevel` of the site), written as `review/2`.
//! Every decision carries who made it (`actor`: `user`, `auto` or `agent`); `tpdec/2` keeps a history per row, and only the user changes a user decision:
//! a later `agent` or `auto` entry is refused (`err.flow.review.user_decision`) and listed. A decision the rules refuse is listed and never counted.

use std::collections::BTreeMap;

use mzlab_core::error::{Error, Result};
use mzlab_core::idxread::ReadAt;
use mzlab_core::json::{parse, Out, Value};

use super::store;
use crate::store_read::{read_table_from, Slice};

pub const SCHEMA: &str = "review/2";
/// The schema of the decisions (`tpdec/2`): `{"rows": {rowKey: [{"l": level, "n": note, "a": actor}, ...]}}`, the entries of a row in the order they were made.
pub const DECISIONS_SCHEMA: &str = "tpdec/2";
/// The first schema (`{"rows": {rowKey: {"l": level, "n": note}}}`), still read: every decision in it is the user's.
pub const DECISIONS_SCHEMA_V1: &str = "tpdec/1";
/// Who makes a decision: the person, the programme by itself, or an assistant or external agent.
pub const ACTORS: [&str; 3] = ["user", "auto", "agent"];
/// The key of the refusal of an entry that would overwrite a user decision.
pub const ERR_USER_DECISION: &str = "err.flow.review.user_decision";
/// The levels that can be decided, in the order of `LIVELLI.ORDER`.
pub const LEVELS: [&str; 8] = ["1", "2a", "2b", "3a", "3b", "4", "5", "0"];
/// The decision «not a TP».
pub const NOT_TP: &str = "nottp";
const NOTE_MAX: usize = 200;

/// Why the rules refuse `level` on a row proposed at `proposed` (`""` when it has none), `None` when it is allowed. A standard is never marked here, so 1 is refused.
pub fn refusal(proposed: &str, level: &str) -> Option<&'static str> {
    if level.is_empty() || level == NOT_TP {
        return None;
    }
    if !LEVELS.contains(&level) {
        return Some("unknown level");
    }
    if level == "2b" && !["2a", "3a", "3b", "4"].contains(&proposed) {
        return Some("2b needs a row proposed at 2a, 3a, 3b or 4");
    }
    if level == "1" {
        return Some("1 needs a standard marked");
    }
    None
}

/// The key of a row that stays the same between two equal runs: m/z at 0.0001 and RT at 0.05 min (`TPDEC.rowKey` of the page, high resolution).
pub fn row_key(mz: f64, rt: f64) -> String {
    format!("{:.4}@{:.2}", mz, (rt / 0.05).round() * 0.05)
}

fn proposed_of<R: ReadAt>(r: &mut R, size: u64, id: u32) -> Result<String> {
    let Some(text) = store::read_row(r, size, id)? else {
        return Ok(String::new());
    };
    let doc = parse(text.as_bytes())?;
    let sub = doc
        .get("site")
        .and_then(|s| s.get("proposal"))
        .and_then(|p| p.get("sublevel"))
        .and_then(Value::str);
    Ok(sub.unwrap_or("").to_string())
}

/// One entry of a row: level, note, actor.
struct Entry<'a> {
    level: &'a str,
    note: &'a str,
    actor: &'a str,
}

fn entry(d: &Value, v1: bool) -> Entry<'_> {
    let s = |k: &str| d.get(k).and_then(Value::str).unwrap_or("");
    let actor = if v1 { "user" } else { s("a") };
    Entry {
        level: s("l"),
        note: s("n"),
        actor,
    }
}

/// The entry that holds for a row and the later entries refused because they would overwrite a user decision (with the reason, empty for an unknown actor).
fn resolve<'a>(entries: &[Entry<'a>]) -> (Option<usize>, Vec<(usize, &'static str)>) {
    let (mut holds, mut refused, mut by_user) = (None, Vec::new(), false);
    for (i, e) in entries.iter().enumerate() {
        if !ACTORS.contains(&e.actor) {
            refused.push((i, "unknown actor"));
        } else if by_user && e.actor != "user" {
            refused.push((i, "only the user changes a user decision"));
        } else {
            by_user |= e.actor == "user";
            holds = Some(i);
        }
    }
    (holds, refused)
}

/// The entries of each row key of a `tpdec/2` (or `tpdec/1`) document, by key.
fn asked_rows(doc: &Value) -> Result<BTreeMap<&str, Vec<Entry<'_>>>> {
    let schema = doc.get("schema").and_then(Value::str);
    let v1 = schema == Some(DECISIONS_SCHEMA_V1);
    if !v1 && schema != Some(DECISIONS_SCHEMA) {
        return Err(Error::new("error.interp.failed")
            .with("detail", "the decisions are not tpdec/2 or tpdec/1"));
    }
    let mut asked = BTreeMap::new();
    if let Some(rows) = doc.get("rows") {
        for (k, d) in rows.entries() {
            let list = if v1 { std::slice::from_ref(d) } else { d.arr() };
            asked.insert(k.as_str(), list.iter().map(|e| entry(e, v1)).collect());
        }
    }
    Ok(asked)
}

/// The rows of `review/2` as they are written, and the counts of its summary.
#[derive(Default)]
struct Review {
    out: Out,
    n: usize,
    decided: i64,
    not_tp: i64,
    refused: i64,
    unmatched: i64,
    user_kept: i64,
}

impl Review {
    fn row(&mut self, key: &str, id: Option<usize>, proposed: &str, e: &Entry, verdict: [&str; 3]) {
        let note: String = e.note.trim().chars().take(NOTE_MAX).collect();
        let out = &mut self.out;
        out.raw(if self.n == 0 { "" } else { "," });
        self.n += 1;
        out.raw("{\"key\":").str(key).raw(",\"id\":");
        match id {
            Some(i) => out.int(i as i64),
            None => out.raw("null"),
        };
        out.raw(",\"proposed\":").str(proposed);
        out.raw(",\"level\":")
            .str(e.level)
            .raw(",\"note\":")
            .str(&note);
        out.raw(",\"actor\":").str(e.actor);
        out.raw(",\"status\":")
            .str(verdict[0])
            .raw(",\"reason\":")
            .str(verdict[1]);
        out.raw(",\"err\":").str(verdict[2]).raw("}");
    }

    /// The entry that holds for a row, checked with the rules of the levels and counted.
    fn holding(&mut self, key: &str, id: Option<usize>, proposed: &str, e: &Entry) {
        let (status, reason) = match (id, refusal(proposed, e.level)) {
            (None, _) => ("unmatched", ""),
            (_, Some(why)) => ("refused", why),
            _ => ("ok", ""),
        };
        match status {
            "unmatched" => self.unmatched += 1,
            "refused" => self.refused += 1,
            _ if e.level == NOT_TP => self.not_tp += 1,
            _ if !e.level.is_empty() => self.decided += 1,
            _ => {}
        }
        self.row(key, id, proposed, e, [status, reason, ""]);
    }

    fn end(mut self) -> String {
        let out = &mut self.out;
        out.raw("],\"summary\":{\"decided\":").int(self.decided);
        out.raw(",\"not_tp\":").int(self.not_tp);
        out.raw(",\"refused\":").int(self.refused);
        out.raw(",\"unmatched\":").int(self.unmatched);
        out.raw(",\"user_kept\":").int(self.user_kept).raw("}}");
        self.out.0
    }
}

/// `review/2` of the `tpdec/2` (or `tpdec/1`) text `decisions` over the `.mzfeat` `tp` (the rows of its table and the block `interp`).
pub fn review_text(tp: &[u8], decisions: &str) -> Result<String> {
    let doc = parse(decisions.as_bytes())?;
    let asked = asked_rows(&doc)?;
    let size = tp.len() as u64;
    let (table, _) = read_table_from(&mut Slice(tp), size)?;
    let mut keys: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..table.mz.len() {
        keys.entry(row_key(table.mz[i], table.rt[i])).or_insert(i);
    }
    let mut r = Review::default();
    r.out.raw("{\"schema\":").str(SCHEMA).raw(",\"rows\":[");
    for (key, entries) in asked.iter() {
        let id = keys.get(*key).copied();
        let proposed = match id {
            Some(i) => proposed_of(&mut Slice(tp), size, i as u32)?,
            None => String::new(),
        };
        let (holds, over) = resolve(entries);
        if let Some(h) = holds {
            r.holding(key, id, &proposed, &entries[h]);
        }
        for (i, why) in over {
            let err = if why == "unknown actor" {
                ""
            } else {
                ERR_USER_DECISION
            };
            r.user_kept += i64::from(!err.is_empty());
            r.refused += 1;
            r.row(key, id, &proposed, &entries[i], ["refused", why, err]);
        }
    }
    Ok(r.end())
}
