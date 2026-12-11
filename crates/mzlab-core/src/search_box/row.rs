//! The text pieces of a `search/1` answer: a row as JSON text, and the numbers written as the page writes them (`toFixed`, `String(x)`,
//! `Math.round`). Shared by every group of the search box.

use crate::json::Out;

/// A row as JSON text: kind, label key, values (strings, or raw JSON with `raw`), then `act` closes it with the detail key and the action.
/// Text, not a value tree: the `.wasm` of the engine stays small.
pub struct Row(Out, bool);

impl Row {
    #[inline(never)]
    pub fn new(kind: &str, label: &str) -> Row {
        let mut o = Out::default();
        o.raw("{\"kind\":")
            .str(kind)
            .raw(",\"label_key\":")
            .str(label)
            .raw(",\"values\":{");
        Row(o, false)
    }
    #[inline(never)]
    pub fn raw(mut self, k: &str, json: &str) -> Row {
        self.0
            .raw(if self.1 { "," } else { "" })
            .str(k)
            .raw(":")
            .raw(json);
        self.1 = true;
        self
    }
    #[inline(never)]
    pub fn v(self, k: &str, t: &str) -> Row {
        let q = quote(t);
        self.raw(k, &q)
    }
    /// The row closed with its detail key and its action: `args` is a JSON object text.
    #[inline(never)]
    pub fn act(mut self, detail: &str, verb: &str, args: &str) -> String {
        self.0
            .raw("},\"detail_key\":")
            .str(detail)
            .raw(",\"action\":{\"verb\":")
            .str(verb);
        self.0.raw(",\"args\":").raw(args).raw("}}");
        self.0 .0
    }
}

/// A JSON string.
#[inline(never)]
pub fn quote(t: &str) -> String {
    let mut o = Out::default();
    o.str(t);
    o.0
}

/// A JSON number (null when not finite).
#[inline(never)]
pub fn jn(v: f64) -> String {
    let mut o = Out::default();
    o.num(v);
    o.0
}

/// `toFixed`: `d` decimals, never «-0».
pub fn fixed(v: f64, d: usize) -> String {
    let s = format!("{v:.d$}");
    match s.strip_prefix('-') {
        Some(r) if r.bytes().all(|c| c == b'0' || c == b'.') => r.to_string(),
        _ => s,
    }
}

/// The shortest text of a number (`String(x)` of the page).
pub fn short(v: f64) -> String {
    format!("{v}")
}

/// Rounded to the unit, halves up (`Math.round`).
pub fn unit(v: f64) -> String {
    short((v + 0.5).floor())
}

pub(super) fn signed(v: f64, d: usize) -> String {
    format!("{}{}", if v >= 0.0 { "+" } else { "−" }, fixed(v.abs(), d))
}
