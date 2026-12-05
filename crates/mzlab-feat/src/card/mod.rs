//! `feature-card/1`: one stand-alone HTML page for one feature (a row of a feature table). The slots of `feature-slots/1` in their fixed order, each with its
//! facts, its SVG chart when there are points (XIC of every file on one scale, kinetics, MS1 at the apex, MS2) or the step and command that fill it; a provenance
//! footer (table and input files with SHA-256, the recipe and its step versions, the trace window) and the mzLab citation. No clock and no external resource:
//! the same bytes on the site, in the app and from the CLI. The table's side (`feature-card-docs/1`: slots, row, kinetics, recipe, files) is read by
//! `mzlab_ops` (`.wasm` `slots`); the page is drawn here from it (`.wasm` `msnfigura`). Written with `H`: no `format!` and no float formatting of `core::fmt`.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, Value};

use crate::samples::Sample;

mod svg;

pub const SCHEMA: &str = "feature-card/1";
/// The table's side of the page, one JSON text: `{schema, slots, row, kinetics, recipe, files: [{file, sha256, kind, time_min}]}`.
pub const DOCS: &str = "feature-card-docs/1";

/// What the page is drawn from, all made by the engine for the same row.
struct Input<'a> {
    table: &'a str,
    table_sha256: &'a str,
    recipe: &'a str,
}

const CSS: &str = "body{font:14px/1.4 system-ui,sans-serif;color:#1d2330;background:#fff;margin:16px auto;max-width:1100px;padding:0 12px}\
h1{font-size:20px;margin:0}h2{font-size:15px;margin:0 0 4px;display:flex;justify-content:space-between;gap:8px}h2 span{font-weight:400;font-size:12px;color:#5b6472}\
.g{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:10px;margin:12px 0}\
section{border:1px solid #c9ced6;border-radius:6px;padding:8px}section[data-state=filled] h2 span{color:#1b6e3a}\
p{margin:3px 0}.m{color:#5b6472;font-size:12px}code{font-size:12px;overflow-wrap:anywhere}\
svg{width:100%;height:auto;display:block}svg text{font-size:10px;fill:#5b6472}.ax{stroke:#5b6472;fill:none}\
ul.lg{list-style:none;padding:0;margin:4px 0;font-size:12px;display:flex;flex-wrap:wrap;gap:2px 12px}ul.lg svg{width:24px;display:inline;vertical-align:middle}\
table{border-collapse:collapse;font-size:12px;width:100%}td,th{border-bottom:1px solid #e3e6ea;padding:2px 4px;text-align:left;vertical-align:top}\
footer{border-top:2px solid #1d2330;margin-top:12px;padding-top:6px}pre{white-space:pre-wrap;overflow-wrap:anywhere;font-size:11px}\
@media print{section{break-inside:avoid}}";

const TITLE: [(&str, &str); 7] = [
    ("structure", "Structure"),
    ("xic", "Peak / XIC"),
    ("kinetics", "Kinetics"),
    ("ms2", "MS2"),
    ("isotopes", "Isotopes / adducts"),
    ("uv", "UV-Vis"),
    ("sim", "SIM / MRM"),
];

const WHY: [(&str, &str); 4] = [
    ("no_identity", "This table holds no identity."),
    ("files_do_not_cover", "No file covers this feature."),
    (
        "no_time_axis",
        "The files have no time axis (two or more times are needed).",
    ),
    ("not_a_transition_table", "This is not a transition table."),
];

/// The page being written: raw text, escaped text and numbers with fixed decimals. Never inlined: one call each instead of a copy of `push_str` per piece.
#[derive(Default)]
pub(crate) struct H(pub(crate) String);

impl H {
    #[inline(never)]
    pub(crate) fn t(&mut self, s: &str) -> &mut Self {
        self.0.push_str(s);
        self
    }
    /// Text that can sit in HTML text and attribute values.
    #[inline(never)]
    pub(crate) fn e(&mut self, s: &str) -> &mut Self {
        for c in s.chars() {
            match c {
                '&' => self.0.push_str("&amp;"),
                '<' => self.0.push_str("&lt;"),
                '>' => self.0.push_str("&gt;"),
                '"' => self.0.push_str("&quot;"),
                _ => self.0.push(c),
            }
        }
        self
    }
    /// A whole number.
    #[inline(never)]
    pub(crate) fn i(&mut self, mut n: u64) -> &mut Self {
        let mut d = [0u8; 20];
        let mut k = d.len();
        loop {
            k -= 1;
            d[k] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        for b in &d[k..] {
            self.0.push(char::from(*b));
        }
        self
    }
    /// A number with `d` decimals (half away from zero), `–` when there is none.
    #[inline(never)]
    pub(crate) fn n(&mut self, v: Option<f64>, d: u32) -> &mut Self {
        let Some(x) = v.filter(|x| x.is_finite()) else {
            return self.t("–");
        };
        let p = 10u64.pow(d);
        let m = (x.abs() * p as f64).round();
        if m >= 1.8e19 {
            return self.t(if x < 0.0 { "-∞" } else { "∞" });
        }
        let m = m as u64;
        if x < 0.0 && m != 0 {
            self.t("-");
        }
        self.i(m / p);
        if d > 0 {
            self.t(".");
            let f = m % p;
            let mut q = p / 10;
            while q > 1 && f < q {
                self.t("0");
                q /= 10;
            }
            self.i(f);
        }
        self
    }
    #[inline(never)]
    fn p(&mut self, muted: bool) -> &mut Self {
        self.t(if muted { "<p class=\"m\">" } else { "<p>" })
    }
}

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::f64)
}

fn text<'v>(v: &'v Value, k: &str) -> Option<&'v str> {
    v.get(k).and_then(Value::str)
}

fn doc(t: &str) -> Result<Option<Value>> {
    if t.trim().is_empty() {
        return Ok(None);
    }
    parse(t.as_bytes())
        .map(Some)
        .map_err(|_| Error::new("error.badView"))
}

/// The facts of a filled slot, as text: every number is the engine's, none is computed here.
fn facts(o: &mut H, slot: &str, e: &Value, row: &Value) {
    match slot {
        "structure" => {
            o.p(false).t("Neutral mass ").n(num(e, "neutral"), 4);
            if let Some(a) = text(e, "adduct") {
                o.t(" · ").e(a);
            }
            let src = e.get("sources").map_or(&[][..], Value::arr);
            for (k, w) in src.iter().filter_map(Value::str).enumerate() {
                o.t(if k == 0 { " · from " } else { ", " }).e(w);
            }
            o.t("</p>");
        }
        "xic" => {
            o.p(false).n(num(e, "files"), 0).t(" files: ");
            for (k, (key, word)) in [
                ("detected", " detected"),
                ("filled", " filled"),
                ("targeted", " targeted"),
                ("absent", " absent"),
                ("na", " not acquired"),
            ]
            .iter()
            .enumerate()
            {
                o.t(if k == 0 { "" } else { ", " })
                    .n(num(e, key), 0)
                    .t(word);
            }
            let q = row.get("quality");
            let qn = |k| q.and_then(|q| num(q, k));
            o.t("</p>").p(true).t("Apex ").n(num(row, "rt"), 2);
            o.t(" min · peak edges ")
                .n(num(e, "rt_lo"), 2)
                .t("–")
                .n(num(e, "rt_hi"), 2);
            o.t(" min · S/N ")
                .n(qn("snr"), 1)
                .t(" · FWHM ")
                .n(qn("fwhm"), 2);
            o.t(" · shape ").n(qn("shape"), 2).t("</p>");
        }
        "kinetics" => {
            o.p(false).n(num(e, "points"), 0).t(" points at ");
            for (k, t) in e
                .get("times_min")
                .map_or(&[][..], Value::arr)
                .iter()
                .enumerate()
            {
                o.t(if k == 0 { "" } else { ", " }).n(t.f64(), 1);
            }
            o.t(" min</p>");
        }
        "ms2" => {
            if let Some(f) = text(e, "file") {
                o.p(false).t("File ").e(f);
                if let Some(x) = num(e, "purity") {
                    o.t(" · precursor purity ").n(Some(x), 2);
                }
                o.t("</p>");
            }
            for k in e.get("links").map_or(&[][..], Value::arr) {
                o.p(false)
                    .e(text(k, "file").unwrap_or(""))
                    .t(" · CE ")
                    .n(num(k, "ce"), 1);
                o.t(" · apex ")
                    .n(num(k, "apex_rt"), 2)
                    .t(" min · ")
                    .n(num(k, "n_scans"), 0);
                o.t(" scans · precursor ")
                    .n(num(k, "precursor"), 4)
                    .t(" · ");
                o.e(text(k, "ion").unwrap_or(""))
                    .t(if text(k, "by") == Some("user") {
                        " · linked by the user</p>"
                    } else {
                        " · automatic</p>"
                    });
                if let Some(s) = text(k, "sha256") {
                    o.p(true).t("Index <code>").e(s).t("</code></p>");
                }
            }
        }
        "isotopes" => {
            o.p(false).t("M+1/M ").n(num(e, "iso_m1"), 3);
            if let Some(a) = text(e, "adduct") {
                o.t(" · ").e(a);
            }
            if let Some(n) = num(e, "family_size") {
                o.t(" · ").n(Some(n), 0).t(" ions in the family");
            }
            o.t("</p>");
        }
        "sim" => {
            o.p(false)
                .t("Q1 ")
                .n(num(e, "q1"), 3)
                .t(" → Q3 ")
                .n(num(e, "q3"), 3)
                .t("</p>");
        }
        _ => {}
    }
}

const NO_TRACES: &str = "<p class=\"m\">Chart: the .mzidx of the files were not read (mzlab-cli table card --index DIR, or open the files in the Data view).</p>";

/// The chart of a slot from the traces and the kinetics, or the line that says why there is none.
fn chart(o: &mut H, slot: &str, c: &Ctx) {
    match slot {
        "xic" => match &c.traces {
            Some(t) => svg::xic(o, t, c.samples, c.row),
            None => {
                o.t(NO_TRACES);
            }
        },
        "kinetics" => {
            if let Some(k) = c.kin {
                svg::kinetics(o, k, "area");
                svg::kinetics(o, k, "height");
                o.p(true).t("Each measure divided by its row maximum; mean with SD bars, replicates as small marks (hollow: absent, at 0); a time not acquired is a gap.</p>");
            }
        }
        "isotopes" | "ms2" => {
            let ms2 = slot == "ms2";
            let Some(t) = &c.traces else {
                o.t(NO_TRACES);
                return;
            };
            match t
                .get(if ms2 { "ms2" } else { "ms1" })
                .filter(|s| !s.is_null())
            {
                Some(s) => {
                    svg::sticks(o, s);
                    o.p(true).t(match num(t, "polarity") {
                        Some(x) if x < 0.0 => "ESI−",
                        Some(_) => "ESI+",
                        None => "polarity not recorded",
                    });
                    if ms2 {
                        o.t(" · precursor ").n(num(s, "prec"), 4);
                    } else {
                        o.t(" · MS1 at ").n(num(s, "rt"), 2).t(" min");
                    }
                    o.t(" · ").e(text(s, "file").unwrap_or("")).t("</p>");
                }
                None => {
                    o.p(true).t(if ms2 {
                        "No MS2 scan of this row in the files.</p>"
                    } else {
                        "No MS1 scan at the apex.</p>"
                    });
                }
            }
        }
        _ => {}
    }
}

struct Ctx<'a> {
    row: &'a Value,
    kin: Option<&'a Value>,
    traces: Option<Value>,
    samples: &'a [Sample],
}

fn section(o: &mut H, s: &Value, c: &Ctx) {
    let slot = text(s, "slot").unwrap_or("");
    let state = text(s, "state").unwrap_or("empty");
    let title = TITLE.iter().find(|x| x.0 == slot).map_or(slot, |x| x.1);
    o.t("<section data-slot=\"")
        .e(slot)
        .t("\" data-state=\"")
        .e(state);
    o.t("\"><h2>").e(title).t(match state {
        "filled" => "<span>✓ filled</span></h2>",
        "na" => "<span>– not applicable</span></h2>",
        _ => "<span>○ empty</span></h2>",
    });
    if state == "filled" {
        if let Some(e) = s.get("evidence") {
            facts(o, slot, e, c.row);
        }
        chart(o, slot, c);
        if let Some(src) = s.get("source") {
            o.p(true)
                .t("Source: ")
                .e(text(src, "output").unwrap_or("this table"));
            if let Some(w) = text(src, "step") {
                o.t(" · step <code>").e(w).t("</code>");
            }
            let n = src.get("files").map_or(0, |f| f.arr().len());
            o.t(" · ").i(n as u64).t(if n == 1 {
                " input file</p>"
            } else {
                " input files</p>"
            });
        }
    } else {
        let why = text(s, "reason")
            .and_then(|r| WHY.iter().find(|x| x.0 == r))
            .map_or("Nothing in this table yet.", |x| x.1);
        o.p(false).t(why).t("</p>");
        let f = s.get("fill");
        let (step, cmd) = (
            f.and_then(|f| text(f, "step")),
            f.and_then(|f| text(f, "command")),
        );
        if state == "empty" && (step.is_some() || cmd.is_some()) {
            o.p(true).t("Fill it with ");
            if let Some(w) = step {
                o.t("step <code>").e(w).t("</code>");
            }
            if let Some(w) = cmd {
                o.t(if step.is_some() {
                    " or <code>"
                } else {
                    "<code>"
                })
                .e(w)
                .t("</code>");
            }
            o.t(".</p>");
        }
    }
    o.t("</section>");
}

/// The `name@version` of every step the recipe names, in the order of the text, each once.
fn step_versions(recipe: &str) -> Vec<&str> {
    let b = recipe.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'.';
    let mut out: Vec<&str> = Vec::new();
    for (i, c) in b.iter().enumerate() {
        if *c != b'@' {
            continue;
        }
        let mut a = i;
        while a > 0 && word(b[a - 1]) {
            a -= 1;
        }
        let mut z = i + 1;
        while z < b.len() && b[z].is_ascii_digit() {
            z += 1;
        }
        let w = &recipe[a..z];
        if z > i + 1 && b[a..i].contains(&b'.') && !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

fn table_name<'a>(i: &Input<'a>) -> &'a str {
    if i.table.is_empty() {
        "(unnamed)"
    } else {
        i.table
    }
}

fn footer(o: &mut H, i: &Input, c: &Ctx) {
    let samples = c.samples;
    o.t("<footer><h2>Provenance</h2><p>Table ").e(table_name(i));
    o.t(" · SHA-256 <code>").e(i.table_sha256).t("</code></p>");
    if i.recipe.trim().is_empty() {
        o.p(false).t("Plan: the table records no recipe.</p>");
    } else {
        o.p(false).t("Steps: ");
        let steps = step_versions(i.recipe);
        if steps.is_empty() {
            o.t("no step version in the recipe");
        }
        for (k, s) in steps.iter().enumerate() {
            o.t(if k == 0 { "<code>" } else { ", <code>" })
                .e(s)
                .t("</code>");
        }
        o.t("</p><details><summary>Plan (the recipe of the table)</summary><pre>")
            .e(i.recipe)
            .t("</pre></details>");
    }
    match &c.traces {
        Some(t) => {
            let w = t.get("window");
            o.p(true)
                .t("Charts read from the .mzidx of the files, window ");
            o.n(w.and_then(|w| num(w, "value")), 3).t(" ");
            o.e(w.and_then(|w| text(w, "unit")).unwrap_or(""))
                .t(".</p>");
        }
        None => {
            o.p(true)
                .t("No trace was read: the page holds the table's facts only.</p>");
        }
    }
    o.t("<table><tr><th>File</th><th>Kind</th><th>Time (min)</th><th>SHA-256</th></tr>");
    for s in samples {
        o.t("<tr><td>")
            .e(&s.file)
            .t("</td><td>")
            .e(&s.kind)
            .t("</td><td>");
        o.n(s.time_min, 2)
            .t("</td><td><code>")
            .e(&s.sha256)
            .t("</code></td></tr>");
    }
    o.t("</table>").p(true).t("Made with mzLab; please cite: ");
    o.e(&mzlab_core::cite::text());
    o.t(". The page holds no date or time, so the site, the app and the CLI write the same bytes.</p></footer>");
}

/// The `feature-card-docs/1` of a row: its slots, `row/2`, `kin-series/1`, the recipe of the table and its files (name, SHA-256, kind, time) in the table's order.
pub fn docs(slots: &str, row: &str, kinetics: &str, recipe: &str, files: &[Sample]) -> String {
    let mut o = mzlab_core::json::Out::default();
    o.raw("{\"schema\":")
        .str(DOCS)
        .raw(",\"slots\":")
        .raw(slots);
    o.raw(",\"row\":")
        .raw(row)
        .raw(",\"kinetics\":")
        .raw(kinetics);
    o.raw(",\"recipe\":").str(recipe).raw(",\"files\":[");
    for (k, s) in files.iter().enumerate() {
        o.raw(if k == 0 { "{\"file\":" } else { ",{\"file\":" })
            .str(&s.file);
        o.raw(",\"sha256\":")
            .str(&s.sha256)
            .raw(",\"kind\":")
            .str(&s.kind);
        o.raw(",\"time_min\":").opt(s.time_min).raw("}");
    }
    o.raw("]}");
    o.0
}

/// The page of one row from its `feature-card-docs/1` and, when read, its `row_traces/2` (`traces`, empty: none); `table` names the table (empty: none) and
/// `table_sha256` is the SHA-256 of its bytes.
pub fn page(docs: &str, traces: &str, table: &str, table_sha256: &str) -> Result<String> {
    let bad = || Error::new("error.badView");
    let d = doc(docs)?.ok_or_else(bad)?;
    if text(&d, "schema") != Some(DOCS) {
        return Err(bad());
    }
    let (slots, row) = (
        d.get("slots").ok_or_else(bad)?,
        d.get("row").ok_or_else(bad)?,
    );
    let id = num(slots, "id").ok_or_else(bad)?;
    let traces = doc(traces)?;
    // traces of another row would draw the wrong charts
    if traces.as_ref().is_some_and(|t| num(t, "id") != Some(id)) {
        return Err(bad());
    }
    let files: Vec<Sample> = d
        .get("files")
        .map_or(&[][..], Value::arr)
        .iter()
        .map(|f| Sample {
            file: text(f, "file").unwrap_or("").into(),
            sha256: text(f, "sha256").unwrap_or("").into(),
            kind: text(f, "kind").unwrap_or("").into(),
            time_min: num(f, "time_min"),
            replicate: 0,
            group: String::new(),
            conc: None,
            unit: None,
            order: 0,
            istd: false,
            note: String::new(),
        })
        .collect();
    let c = Ctx {
        row,
        kin: d.get("kinetics").filter(|k| !k.is_null()),
        traces,
        samples: &files,
    };
    let i = Input {
        table,
        table_sha256,
        recipe: text(&d, "recipe").unwrap_or(""),
    };
    let (mz, rt) = (num(slots, "mz"), num(slots, "rt"));
    let mut o = H::default();
    o.t("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta name=\"generator\" content=\"mzLab ");
    o.t(mzlab_core::cite::VERSION)
        .t("\"><meta name=\"mzlab-schema\" content=\"")
        .t(SCHEMA);
    o.t("\"><title>Feature ")
        .n(Some(id), 0)
        .t(" · m/z ")
        .n(mz, 4)
        .t("</title><style>")
        .t(CSS);
    o.t("</style></head><body><header><h1>Feature ")
        .n(Some(id), 0)
        .t(" · m/z ")
        .n(mz, 4);
    o.t(" · RT ")
        .n(rt, 2)
        .t(" min</h1>")
        .p(true)
        .t("Table ")
        .e(table_name(&i))
        .t(" · ");
    o.i(files.len() as u64)
        .t(" files</p></header><main class=\"g\">");
    for s in slots.get("slots").map_or(&[][..], Value::arr) {
        section(&mut o, s, &c);
    }
    o.t("</main>");
    footer(&mut o, &i, &c);
    o.t("</body></html>\n");
    Ok(o.0)
}

#[cfg(test)]
mod tests;
