//! The UV-Vis section of the feature card when a `feature-uv/1` answer is given (`mzlab-cli table uv`, the Show button of the UV-Vis slot): the delay and
//! where it comes from, the lambda max and its basis, the UV peak, the rows inside it (listed, never decided) and the spectrum at the apex with its
//! difference against the blank. Every number is the engine's answer; nothing is computed here but the drawing.

use mzlab_core::json::Value;

use super::svg::{floats, key, path, range, Frame};
use super::{num, text, H};

const SPEC: &str = "#0072b2";
const DIFF: &str = "#d55e00";
const DASH: &str = "\" stroke-dasharray=\"6 3";

/// The words of `delay.source` and of `lambda_max.basis`, as the UV-Vis slot of the site says them.
fn words(k: &str) -> &str {
    match k {
        "auto" => "estimated",
        "user" => "given",
        "none" => "no UV peak matched the TIC, 0 used",
        "difference" => "difference against the blank",
        "peak_edges" => "apex less the peak edges",
        "apex" => "apex spectrum",
        _ => k,
    }
}

fn facts(o: &mut H, u: &Value) {
    let dl = u.get("delay");
    let src = dl.and_then(|d| text(d, "source")).unwrap_or("");
    o.p(true)
        .t("UV time ")
        .n(num(u, "rt_uv"), 3)
        .t(" min = MS time ");
    o.n(num(u, "rt_ms"), 3)
        .t(" − delay ")
        .n(dl.and_then(|d| num(d, "min")), 3);
    o.t(" min (")
        .e(words(src))
        .t(", <code>")
        .e(src)
        .t("</code>)</p>");
    match u.get("lambda_max").filter(|v| !v.is_null()) {
        Some(l) => {
            o.p(false).t("λ max ").n(num(l, "nm"), 1).t(" nm · ");
            o.n(num(l, "mau"), 2)
                .t(" mAU · ")
                .e(words(text(l, "basis").unwrap_or("")))
                .t("</p>");
        }
        None => {
            o.p(false).t("λ max: none</p>");
        }
    }
    let peak = u.get("peak").filter(|v| !v.is_null());
    match peak {
        Some(k) => {
            o.p(true).t("UV peak ").n(num(k, "left"), 2).t("–");
            o.n(num(k, "right"), 2)
                .t(" min · height ")
                .n(num(k, "height"), 2);
            o.t(" mAU · S/N ").n(num(k, "snr"), 1).t("</p>");
        }
        None => {
            o.p(true).t("No UV peak at this time.</p>");
        }
    }
    let co = u.get("coeluting").map_or(&[][..], Value::arr);
    if !co.is_empty() {
        o.p(false)
            .t("Other rows inside the UV peak (possible co-elution): ");
        for (k, r) in co.iter().enumerate() {
            o.t(if k == 0 { "#" } else { "; #" }).n(num(r, "id"), 0);
            o.t(" m/z ")
                .n(num(r, "mz"), 4)
                .t(" at ")
                .n(num(r, "rt_ms"), 2)
                .t(" min");
        }
        o.t("</p>");
    } else if peak.is_some() {
        o.p(true).t("No other row inside the UV peak.</p>");
    }
    let warn = u.get("warnings").map_or(&[][..], Value::arr);
    for (k, w) in warn.iter().filter_map(Value::str).enumerate() {
        o.t(if k == 0 {
            "<p class=\"m\">Warnings: <code>"
        } else {
            "</code>, <code>"
        })
        .e(w);
    }
    if warn.iter().any(|w| w.str().is_some()) {
        o.t("</code></p>");
    }
}

/// The spectrum at the apex (solid) and, dashed, its difference against the blank, on one scale; the dotted vertical line is the lambda max.
fn chart(o: &mut H, u: &Value) {
    let spec = u.get("spectrum");
    let nm = floats(spec.and_then(|s| s.get("nm")));
    let a = floats(spec.and_then(|s| s.get("mau")));
    let d = u.get("diff").and_then(|d| d.get("spectrum"));
    let (dn, db) = (
        floats(d.and_then(|s| s.get("nm"))),
        floats(d.and_then(|s| s.get("mau"))),
    );
    let Some((lo, hi)) = range(nm.iter().chain(&dn).copied()) else {
        o.t("<p class=\"m\">The spectrum has no point.</p>");
        return;
    };
    let (y0, y1) = range(a.iter().chain(&db).copied()).unwrap_or((0.0, 0.0));
    let f = Frame::span(lo, hi, y0.min(0.0), y1);
    f.open(o, "UV-Vis spectrum at the apex", "nm", "mAU", 0, 1);
    if let Some(l) = u
        .get("lambda_max")
        .and_then(|l| num(l, "nm"))
        .filter(|x| x.is_finite())
    {
        o.t("<path stroke=\"#1b6e3a\" stroke-dasharray=\"2 2\" d=\"M")
            .n(Some(f.x(l)), 1);
        o.t(",8V146\"/>");
    }
    path(o, &f, &nm, &a, SPEC, "");
    if d.is_some() {
        path(o, &f, &dn, &db, DIFF, DASH);
    }
    o.t("</svg><ul class=\"lg\">");
    key(o, SPEC, "");
    o.t("spectrum at ")
        .n(spec.and_then(|s| num(s, "rt0")), 3)
        .t(" min</li>");
    if d.is_some() {
        key(o, DIFF, DASH);
        o.t("difference against the blank (same time, no shift, no scale)</li>");
    }
    o.t("</ul>");
}

/// The body of the UV-Vis section from a `feature-uv/1`: facts, chart and source.
pub(super) fn body(o: &mut H, u: &Value) {
    facts(o, u);
    chart(o, u);
    o.p(true)
        .t("Source: <code>feature-uv/1</code> of <code>mzlab-cli table uv</code> or of Show in the UV-Vis slot.</p>");
}
