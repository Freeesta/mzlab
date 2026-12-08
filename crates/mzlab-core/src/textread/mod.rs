//! `read/1`: ONE reader for every typed text. It takes a text and a context (`hr`, `pol`, `want`, `ans`) and returns EVERY valid reading, ranked, each with its
//! score and its fields; it never picks one silently and it names the bad part of a text that reads as nothing. The five old guesses of the page
//! (`ricClassify`, `calcola.js`, `looksLikeSmiles`, the molecules search, `split_offset`) are meant to call it; the ranking rule is in `docs/agenti/text-read.md`.

mod chem;
mod expr;
mod num;
mod route;

pub use route::route;

use crate::error::Error;
use crate::json::Out;

/// The kinds, in the order that breaks a tie of scores; `name` and `command` are slots that NAMES-ONE-SEARCH and COMMANDS-FUZZY fill.
pub const KINDS: [&str; 10] = [
    "mz", "rt", "range", "number", "expr", "formula", "smiles", "inchi", "name", "command",
];

/// What the field around the text knows. `want` empty = every kind; `ans` is the value of `Ans` in an expression.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    pub hr: bool,
    pub pol: i8,
    pub want: Vec<String>,
    pub ans: Option<f64>,
}

impl Ctx {
    pub fn wants(&self, kind: &str) -> bool {
        self.want.is_empty() || self.want.iter().any(|w| w == kind)
    }
}

/// A field of a reading.
#[derive(Debug, Clone, PartialEq)]
pub enum V {
    N(f64),
    I(i64),
    S(String),
    B(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub kind: &'static str,
    pub score: u8,
    pub fields: Vec<(&'static str, V)>,
}

impl Reading {
    pub fn new(kind: &'static str, score: u8) -> Self {
        Reading {
            kind,
            score,
            fields: Vec::new(),
        }
    }
    pub fn n(mut self, k: &'static str, v: f64) -> Self {
        self.fields.push((k, V::N(v)));
        self
    }
    pub fn s(mut self, k: &'static str, v: &str) -> Self {
        self.fields.push((k, V::S(v.to_string())));
        self
    }
    pub fn i(mut self, k: &'static str, v: i64) -> Self {
        self.fields.push((k, V::I(v)));
        self
    }
    pub fn b(mut self, k: &'static str, v: bool) -> Self {
        self.fields.push((k, V::B(v)));
        self
    }
}

/// Why a text is not a reading of one kind: an `err.read.*` key, the part (character positions `[from, to)` of the text) and `prio`, how likely this
/// kind was what the text meant (the highest one is the error shown when nothing reads).
#[derive(Debug, Clone, PartialEq)]
pub struct Bad {
    pub prio: u8,
    pub key: &'static str,
    pub span: (usize, usize),
}

/// The answer: the readings by descending score and, when there is none, the error of the most likely intent.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub readings: Vec<Reading>,
    pub error: Option<Bad>,
}

/// Every valid reading of `text`.
pub fn read(text: &str, ctx: &Ctx) -> Answer {
    let lead = text.chars().take_while(|c| c.is_whitespace()).count();
    let t = text.trim();
    let mut readings = Vec::new();
    let mut bad = Vec::new();
    if !t.is_empty() {
        num::readings(t, ctx, &mut readings, &mut bad);
        expr::readings(t, ctx, &mut readings, &mut bad);
        chem::readings(t, ctx, &mut readings, &mut bad);
    }
    readings.retain(|r| ctx.wants(r.kind));
    // stable: equal scores keep the order of KINDS
    crate::sortc::slice_by_key(&mut readings, |r| {
        (
            std::cmp::Reverse(r.score),
            KINDS.iter().position(|k| *k == r.kind),
        )
    });
    let error = if readings.is_empty() {
        let mut b = bad
            .into_iter()
            .max_by_key(|b| b.prio)
            .unwrap_or_else(|| Bad {
                prio: 0,
                key: if t.is_empty() {
                    "err.read.empty"
                } else {
                    "err.read.unknown"
                },
                span: (0, t.chars().count()),
            });
        b.span = (b.span.0 + lead, b.span.1 + lead);
        Some(b)
    } else {
        None
    };
    Answer { readings, error }
}

fn put(o: &mut Out, v: &V) {
    match v {
        V::N(x) => o.num(*x),
        V::I(x) => o.int(*x),
        V::S(x) => o.str(x),
        V::B(x) => o.raw(if *x { "true" } else { "false" }),
    };
}

/// The `read/1` document of an answer: the text and the context as they were read (so the defaults are on record), the readings, the error.
pub fn to_json(text: &str, ctx: &Ctx, a: &Answer) -> String {
    let mut o = Out::default();
    o.raw("{\"schema\":\"read/1\",\"text\":")
        .str(text)
        .raw(",\"ctx\":{\"hr\":")
        .raw(if ctx.hr { "true" } else { "false" })
        .raw(",\"pol\":")
        .int(i64::from(ctx.pol))
        .raw(",\"want\":[");
    for (i, w) in ctx.want.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).str(w);
    }
    o.raw("]},\"readings\":[");
    for (i, r) in a.readings.iter().enumerate() {
        o.raw(if i > 0 { ",{\"kind\":" } else { "{\"kind\":" })
            .str(r.kind)
            .raw(",\"score\":")
            .int(i64::from(r.score));
        for (k, v) in &r.fields {
            o.raw(",").str(k).raw(":");
            put(&mut o, v);
        }
        o.raw("}");
    }
    o.raw("]");
    if let Some(b) = &a.error {
        let part: String = text
            .chars()
            .skip(b.span.0)
            .take(b.span.1.saturating_sub(b.span.0))
            .collect();
        o.raw(",\"error\":{\"key\":")
            .str(b.key)
            .raw(",\"span\":[")
            .int(b.span.0 as i64)
            .raw(",")
            .int(b.span.1 as i64)
            .raw("],\"part\":")
            .str(&part)
            .raw("}");
    }
    o.raw("}");
    o.0
}

pub(crate) fn bad_input(why: &str) -> Error {
    Error::new("err.read.input").with("why", why)
}
