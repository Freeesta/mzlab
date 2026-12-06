//! The user's side of the feature card (`feature-decisions/1`): the identification level and the note the user gave the row, each with its actor, and the
//! drawing of the product on its parent (`drawing` of `interp/1`, proposed by `structure.render`) with its picture (`chem::card_draw`, the `mol draw` engine).
//! Nothing is decided here: the page writes what the document says and who said it. An empty document leaves the page as it was, byte for byte.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::Value;

use super::{doc, num, text, H};

pub const SCHEMA: &str = "feature-decisions/1";

/// The levels a user can decide (`LIVELLI.ORDER` of the site, `levels/1`) and «not a TP» (`nottp` of TPDEC), with their names.
const LEVELS: [(&str, &str); 9] = [
    ("1", "Confirmed"),
    ("2a", "Probable (library)"),
    ("2b", "Probable (diagnostic)"),
    ("3a", "Few candidates (isomers)"),
    ("3b", "Generic class"),
    ("4", "Unequivocal formula"),
    ("5", "Exact mass"),
    ("0", "Unannotated"),
    ("nottp", "Not a transformation product"),
];

/// The note is one line of the Identity tab (at most 200 characters there); an actor is a short name.
const NOTE_MAX: usize = 200;
const BY_MAX: usize = 40;

pub fn bad(field: &'static str, detail: &str) -> Error {
    Error::new("err.card.decisions")
        .with("field", field)
        .with("detail", detail.to_string())
}

fn short(v: &Value, k: &'static str, max: usize) -> Result<()> {
    match v.get(k) {
        None | Some(Value::Null) => Ok(()),
        Some(Value::Str(s)) if s.chars().count() <= max => Ok(()),
        Some(Value::Str(_)) => Err(bad(k, "too long")),
        Some(_) => Err(bad(k, "not a text")),
    }
}

/// The document checked (`None` when the text is empty): schema, row id, a known level, a note and actors of bounded length, and a structure with
/// its parent SMILES and a drawing of a known mode.
pub fn read(t: &str) -> Result<Option<Value>> {
    let Some(d) = doc(t).map_err(|_| bad("schema", "not JSON"))? else {
        return Ok(None);
    };
    if text(&d, "schema") != Some(SCHEMA) {
        return Err(bad("schema", text(&d, "schema").unwrap_or("none")));
    }
    if num(&d, "id").is_none() {
        return Err(bad("id", "none"));
    }
    short(&d, "level", 8)?;
    let lv = text(&d, "level").unwrap_or("");
    if !lv.is_empty() && !LEVELS.iter().any(|l| l.0 == lv) {
        return Err(bad("level", lv));
    }
    short(&d, "note", NOTE_MAX)?;
    short(&d, "by", BY_MAX)?;
    if let Some(s) = d.get("structure").filter(|s| !s.is_null()) {
        if text(s, "smiles").is_none_or(|x| x.trim().is_empty()) {
            return Err(bad("structure.smiles", "none"));
        }
        let mode = s.get("drawing").and_then(|w| text(w, "mode")).unwrap_or("");
        if !["structure", "multicenter", "bracket"].contains(&mode) {
            return Err(bad(
                "structure.drawing",
                if mode.is_empty() { "none" } else { mode },
            ));
        }
        short(s, "by", BY_MAX)?;
        short(s, "svg", 1 << 20)?;
        if text(s, "svg").is_some_and(|x| !safe_svg(x)) {
            return Err(bad("structure.svg", "not a drawing of mol draw"));
        }
    }
    Ok(Some(d))
}

/// The picture goes into the page as it is: only a bare `<svg>` without script, foreign content, links or event attributes (what `mol draw` writes).
fn safe_svg(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    let b = low.as_bytes();
    // ` on` + letters + `=`: an event attribute
    let handler = (0..b.len().saturating_sub(3)).any(|i| {
        let n = b[i + 3..]
            .iter()
            .take_while(|c| c.is_ascii_alphabetic())
            .count();
        &b[i..i + 3] == b" on" && n > 0 && b.get(i + 3 + n) == Some(&b'=')
    });
    low.starts_with("<svg ")
        && low.trim_end().ends_with("</svg>")
        && ![
            "<script",
            "<foreignobject",
            "href",
            "javascript:",
            "<style",
            "<iframe",
            "<image",
        ]
        .iter()
        .any(|w| low.contains(w))
        && !handler
}

/// The document of the row with `id` (`None` when empty); another row's is refused, it would put another decision on this page.
pub(super) fn of(t: &str, id: f64) -> Result<Option<Value>> {
    let d = read(t)?;
    if let Some(x) = d.as_ref().and_then(|d| num(d, "id")).filter(|x| *x != id) {
        let mut h = H::default();
        h.t("id ")
            .n(Some(x), 0)
            .t(", the card is of id ")
            .n(Some(id), 0);
        return Err(bad("id", &h.0));
    }
    Ok(d)
}

fn actor(o: &mut H, by: Option<&str>) {
    match by.filter(|b| !b.trim().is_empty()).unwrap_or("user") {
        "user" => o.t("the user"),
        b => o.t("<code>").e(b).t("</code>"),
    };
}

/// The header lines: the decided level and the note, each with who gave it; nothing when the user gave neither.
pub(super) fn head(o: &mut H, d: &Value) {
    let by = text(d, "by");
    let lv = text(d, "level").unwrap_or("");
    if let Some((k, name)) = LEVELS.iter().find(|l| l.0 == lv) {
        o.p(false).t("Decided level: ");
        if *k == "nottp" {
            o.t("<b>not a TP</b> · ").t(name);
        } else {
            o.t("<b>L").t(k).t("</b> · ").t(name);
        }
        o.t(" · decided by ");
        actor(o, by);
        o.t("</p>");
    }
    if let Some(n) = text(d, "note").filter(|n| !n.trim().is_empty()) {
        o.p(false).t("Note: ").e(n).t(" · written by ");
        actor(o, by);
        o.t("</p>");
    }
}

/// Where the change is, in words, from the mode of the drawing.
fn position(w: Option<&Value>) -> &'static str {
    match (
        w.and_then(|w| text(w, "mode")),
        w.and_then(|w| text(w, "uncertainty")),
    ) {
        (Some("structure"), _) => "position: the marked atom",
        (Some("multicenter"), _) => "position: one atom of the marked ring",
        (_, Some("zone")) => "position: somewhere in the marked zone",
        _ => "position not known: anywhere on the parent",
    }
}

/// The body of the Structure section from the document's structure: picture, change and position, and who proposed it.
pub(super) fn structure(o: &mut H, s: &Value) {
    let w = s.get("drawing");
    match text(s, "svg") {
        Some(svg) => {
            o.t("<div style=\"max-width:360px\">").t(svg).t("</div>");
        }
        None => {
            o.p(true).t("The picture was not drawn.</p>");
        }
    }
    o.p(false)
        .e(w.and_then(|w| text(w, "label")).unwrap_or(""))
        .t(" · ")
        .t(position(w))
        .t("</p>");
    o.p(true).t("Proposed by <code>");
    o.e(text(s, "by").unwrap_or("structure.render"))
        .t("</code> (interp/1) on the parent <code>")
        .e(text(s, "smiles").unwrap_or(""));
    o.t("</code>; orange: the atoms of the change, grey: the atoms a loss removes. The fragments rank the positions; they do not prove one.</p>");
}
