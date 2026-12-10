//! Free tags on the rows of a feature table (`tags/1`): a word like "check", "IS" or "TP?" on a row id. The tags live beside the table (the `tags` key of the
//! view spec, or a `tags/1` document), never in the `.mzfeat`, so detection bytes do not change. Every edit is a line of the document's log with its
//! `actor` and can be undone; the same code answers the site (`table_tags`), the app (`feat/table` `tags`) and `mzlab-cli table tag`.

use std::collections::{BTreeMap, BTreeSet};

use mzlab_core::actor::{self, Actor};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, Out, Value};

use crate::aligned::Aligned;

pub const SCHEMA: &str = "tags/1";
/// Longest tag, in characters.
pub const WORD_MAX: usize = 32;
/// Most edits the log keeps (the oldest are dropped, the tags stay).
pub const LOG_MAX: usize = 1000;

/// The tags of a table: row id to its words (sorted, each once).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tags(BTreeMap<u32, BTreeSet<String>>);

/// One edit of the log: `add` or `remove` of `word` on row `id`, by `actor`.
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub actor: Actor,
    pub id: u32,
    pub add: bool,
    pub word: String,
}

/// A tag word: no space, comma, quote or control character, 1 to `WORD_MAX` characters; `err.tags.word` otherwise.
pub fn word(s: &str) -> Result<String> {
    let w = s.trim();
    let n = w.chars().count();
    let bad = |c: char| c.is_whitespace() || c.is_control() || c == ',' || c == '"' || c == '\\';
    if n == 0 || n > WORD_MAX || w.chars().any(bad) {
        return Err(Error::new("err.tags.word").with("max", WORD_MAX));
    }
    Ok(w.to_string())
}

impl Tags {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn has(&self, id: u32, w: &str) -> bool {
        self.0.get(&id).is_some_and(|s| s.contains(w))
    }
    /// The words of row `id`, sorted.
    pub fn of(&self, id: u32) -> Vec<&str> {
        self.0
            .get(&id)
            .map_or_else(Vec::new, |s| s.iter().map(String::as_str).collect())
    }
    /// Every distinct word, sorted.
    pub fn words(&self) -> Vec<&str> {
        let all: BTreeSet<&str> = self.0.values().flatten().map(String::as_str).collect();
        all.into_iter().collect()
    }
    fn put(&mut self, id: u32, w: &str, add: bool) -> bool {
        if add {
            return self.0.entry(id).or_default().insert(w.to_string());
        }
        let Some(s) = self.0.get_mut(&id) else {
            return false;
        };
        let was = s.remove(w);
        if s.is_empty() {
            self.0.remove(&id);
        }
        was
    }
    /// `{"3":["check"],"7":["IS","TP?"]}`: ids ascending, words sorted; the form of the `tags` key of a view spec.
    pub fn to_json(&self) -> String {
        let mut j = Out::default();
        j.raw("{");
        for (n, (id, s)) in self.0.iter().enumerate() {
            j.raw(if n > 0 { ",\"" } else { "\"" })
                .raw(&id.to_string())
                .raw("\":[");
            for (i, w) in s.iter().enumerate() {
                j.raw(if i > 0 { "," } else { "" }).str(w);
            }
            j.raw("]");
        }
        j.raw("}");
        j.0
    }
    /// From the object of `to_json`; `error.badView` for any other shape.
    pub fn from_value(v: &Value) -> Result<Tags> {
        let bad = || Error::new("error.badView");
        let mut t = Tags::default();
        for (k, list) in v.entries() {
            let id: u32 = k.parse().map_err(|_| bad())?;
            for w in list.arr() {
                let w = word(w.str().ok_or_else(bad)?)?;
                t.put(id, &w, true);
            }
        }
        Ok(t)
    }
}

/// A `tags/1` document: the tags and the log of the edits that made them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Doc {
    pub tags: Tags,
    pub log: Vec<Edit>,
}

impl Doc {
    /// Reads a document; empty text is the empty document (a table nobody tagged yet). `err.tags.read` for anything else.
    pub fn parse(text: &str) -> Result<Doc> {
        if text.trim().is_empty() {
            return Ok(Doc::default());
        }
        let bad = || Error::new("err.tags.read");
        let v = parse(text.as_bytes()).map_err(|_| bad())?;
        if v.get("schema").and_then(Value::str) != Some(SCHEMA) {
            return Err(bad());
        }
        let tags = Tags::from_value(v.get("tags").ok_or_else(bad)?)?;
        let mut log = Vec::new();
        for e in v.get("log").map_or(&[][..], Value::arr) {
            let id = e
                .get("id")
                .and_then(Value::f64)
                .filter(|x| *x >= 0.0 && x.fract() == 0.0)
                .ok_or_else(bad)?;
            let add = match e.get("op").and_then(Value::str) {
                Some("add") => true,
                Some("remove") => false,
                _ => return Err(bad()),
            };
            log.push(Edit {
                actor: actor::of(e)?.ok_or_else(bad)?,
                id: id as u32,
                add,
                word: word(e.get("word").and_then(Value::str).ok_or_else(bad)?)?,
            });
        }
        Ok(Doc { tags, log })
    }
    /// Adds or removes `w` on row `id`; true when something changed (a tag already there, or one not there, is not an edit and not logged).
    pub fn edit(&mut self, id: u32, w: &str, add: bool, by: Actor) -> Result<bool> {
        let w = word(w)?;
        let changed = self.tags.put(id, &w, add);
        if changed {
            self.log.push(Edit {
                actor: by,
                id,
                add,
                word: w,
            });
            if self.log.len() > LOG_MAX {
                self.log.remove(0);
            }
        }
        Ok(changed)
    }
    /// Takes back the last edit of the log; `None` when the log is empty.
    pub fn undo(&mut self) -> Option<Edit> {
        let e = self.log.pop()?;
        self.tags.put(e.id, &e.word, !e.add);
        Some(e)
    }
    /// The canonical text: `{"log":[...],"schema":"tags/1","tags":{...}}`.
    pub fn to_json(&self) -> String {
        let mut j = Out::default();
        j.raw("{\"log\":[");
        for (n, e) in self.log.iter().enumerate() {
            j.raw(if n > 0 { ",{\"actor\":" } else { "{\"actor\":" })
                .str(e.actor.as_str());
            j.raw(",\"id\":")
                .int(i64::from(e.id))
                .raw(",\"op\":")
                .str(if e.add { "add" } else { "remove" });
            j.raw(",\"word\":").str(&e.word).raw("}");
        }
        j.raw("],\"schema\":")
            .str(SCHEMA)
            .raw(",\"tags\":")
            .raw(&self.tags.to_json())
            .raw("}");
        j.0
    }
}

/// The route of the three halves (`table_tags` of the site, `feat/table` `tags` of the app, `mzlab-cli table tag`): `req` is
/// `{"doc": <tags/1 text, "" for none>, "op": "add"|"remove"|"undo"|"list", "id": N, "word": W, "actor": "user"|"auto"|"agent"}` (`id` and `word` for
/// add and remove; `actor` defaults to `user`). The answer is the new `tags/1` text, canonical, so a no-op returns the document as it was; an `id` the table
/// has not is `error.rowNotFound`.
pub fn route(t: &Aligned, req: &str) -> Result<String> {
    let bad = || Error::new("err.tags.read");
    let v = parse(req.as_bytes()).map_err(|_| bad())?;
    let mut doc = Doc::parse(v.get("doc").and_then(Value::str).unwrap_or(""))?;
    let by = match v.get("actor") {
        None => Actor::User,
        Some(a) => a
            .str()
            .and_then(Actor::parse)
            .ok_or_else(|| Error::new("err.oplog.actor").with("actor", a.str().unwrap_or("?")))?,
    };
    match v.get("op").and_then(Value::str) {
        Some(op @ ("add" | "remove")) => {
            let id = v
                .get("id")
                .and_then(Value::f64)
                .filter(|x| *x >= 0.0 && x.fract() == 0.0 && *x <= f64::from(u32::MAX))
                .ok_or_else(bad)? as u32;
            if t.row_of_id(id).is_none() {
                return Err(Error::new("error.rowNotFound").with("id", id));
            }
            doc.edit(
                id,
                v.get("word").and_then(Value::str).ok_or_else(bad)?,
                op == "add",
                by,
            )?;
        }
        Some("undo") => {
            doc.undo();
        }
        Some("list") => {}
        _ => return Err(bad()),
    }
    Ok(doc.to_json())
}

#[cfg(test)]
#[path = "tags_tests.rs"]
mod tests;
