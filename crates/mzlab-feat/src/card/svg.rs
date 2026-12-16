//! The SVG charts of the feature card: the XIC of every file on one intensity scale (blank thin, dark thick: never dashed), the kinetics of one measure per condition
//! (mean with SD bars, replicates, gaps for times not acquired) and a stick spectrum. Coordinates with one decimal, so the bytes do not depend on the platform.

use mzlab_core::json::Value;

use super::H;
use crate::samples::Sample;

/// Colours told apart by people with the common colour-vision deficiencies (Okabe-Ito), cycled by file or condition.
const PAL: [&str; 8] = [
    "#0072b2", "#e69f00", "#009e73", "#cc79a7", "#56b4e9", "#d55e00", "#000000", "#999999",
];
const W: f64 = 340.0;
const HT: f64 = 170.0;
const L: f64 = 44.0;
const R: f64 = 8.0;
const T: f64 = 8.0;
const B: f64 = 24.0;

pub(super) struct Frame {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
}

impl Frame {
    pub(super) fn new(x0: f64, x1: f64, y1: f64) -> Self {
        Frame::span(x0, x1, 0.0, y1)
    }
    /// A frame whose y axis starts at `y0` (a difference spectrum goes below 0); `y0` = 0 gives the coordinates of `new` to the bit.
    pub(super) fn span(x0: f64, x1: f64, y0: f64, y1: f64) -> Self {
        Frame {
            x0,
            x1: if x1 > x0 { x1 } else { x0 + 1.0 },
            y0,
            y1: if y1 > y0 { y1 } else { y0 + 1.0 },
        }
    }
    pub(super) fn x(&self, v: f64) -> f64 {
        L + (v - self.x0) / (self.x1 - self.x0) * (W - L - R)
    }
    pub(super) fn y(&self, v: f64) -> f64 {
        HT - B - (v - self.y0) / (self.y1 - self.y0) * (HT - T - B)
    }
    /// The opening tag, the axes, the end labels of the x axis (`xd` decimals, unit `xu`), the top of the y axis (`yd` decimals) and its name `yu`.
    pub(super) fn open(&self, o: &mut H, label: &str, xu: &str, yu: &str, xd: u32, yd: u32) {
        o.t("<svg viewBox=\"0 0 340 170\" role=\"img\" aria-label=\"")
            .e(label);
        o.t("\"><path class=\"ax\" d=\"M44,8V146H332\"/><text x=\"44\" y=\"162\">")
            .n(Some(self.x0), xd);
        o.t("</text><text x=\"332\" y=\"162\" text-anchor=\"end\">")
            .n(Some(self.x1), xd)
            .t(" ")
            .e(xu);
        o.t("</text><text x=\"41\" y=\"16\" text-anchor=\"end\">")
            .n(Some(self.y1), yd);
        o.t("</text><text x=\"41\" y=\"146\" text-anchor=\"end\">");
        if self.y0 == 0.0 {
            o.t("0");
        } else {
            o.n(Some(self.y0), yd);
        }
        o.t("</text><text x=\"48\" y=\"16\">").e(yu).t("</text>");
    }
}

pub(super) fn floats(v: Option<&Value>) -> Vec<f64> {
    v.map_or(&[][..], Value::arr)
        .iter()
        .map(|x| x.f64().unwrap_or(f64::NAN))
        .collect()
}

/// Line widths (in the chart, in the legend) of a sample kind: a blank is thin, a dark sample thick, the others plain. Lines are never dashed.
fn widths(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "blank" => ("0.7", "1.2"),
        "dark" => ("2", "3.4"),
        _ => (PLAIN_W, KEY_W),
    }
}

pub(super) const PLAIN_W: &str = "1.2";
pub(super) const KEY_W: &str = "2";

/// `x,y` of a point, one decimal each.
fn pt(o: &mut H, x: f64, y: f64) {
    o.n(Some(x), 1).t(",").n(Some(y), 1);
}

/// A polyline over the finite points; a missing value breaks the line.
pub(super) fn path(o: &mut H, f: &Frame, x: &[f64], y: &[f64], col: &str, w: &str) {
    o.t("<path fill=\"none\" stroke-width=\"")
        .t(w)
        .t("\" stroke-linejoin=\"round\" stroke-linecap=\"round\" stroke=\"")
        .t(col)
        .t("\" d=\"");
    let mut pen = false;
    for (a, b) in x.iter().zip(y) {
        if !a.is_finite() || !b.is_finite() {
            pen = false;
            continue;
        }
        o.t(if pen { "L" } else { "M" });
        pt(o, f.x(*a), f.y(*b));
        pen = true;
    }
    o.t("\"/>");
}

/// One entry of a legend: a short line in the colour and width of the series, then its text (written by the caller, then `</li>`).
pub(super) fn key(o: &mut H, col: &str, w: &str) {
    o.t("<li><svg viewBox=\"0 0 24 8\"><line x1=\"0\" y1=\"4\" x2=\"24\" y2=\"4\" stroke-width=\"")
        .t(w)
        .t("\" stroke=\"")
        .t(col)
        .t("\"/></svg> ");
}

pub(super) fn range(v: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    v.filter(|x| x.is_finite()).fold(None, |r, x| {
        Some(r.map_or((x, x), |(a, b): (f64, f64)| (a.min(x), b.max(x))))
    })
}

/// The XIC of every file of `row_traces/2` on one intensity scale, the peak edges of `row/2` shaded, and a legend (file, kind, time).
pub(super) fn xic(o: &mut H, t: &Value, s: &[Sample], row: &Value) {
    let lines: Vec<(Vec<f64>, Vec<f64>)> = t
        .get("xic")
        .map_or(&[][..], Value::arr)
        .iter()
        .map(|x| (floats(x.get("rt")), floats(x.get("y"))))
        .collect();
    let Some((lo, hi)) = range(lines.iter().flat_map(|l| l.0.iter().copied())) else {
        o.t("<p class=\"m\">No XIC point in the window of the files.</p>");
        return;
    };
    let top = range(lines.iter().flat_map(|l| l.1.iter().copied())).map_or(0.0, |r| r.1);
    let f = Frame::new(lo, hi, top);
    f.open(
        o,
        "XIC of every file on one intensity scale",
        "min",
        "intensity",
        2,
        0,
    );
    let edge = |k| row.get(k).and_then(Value::f64).filter(|v| v.is_finite());
    if let (Some(a), Some(b)) = (edge("rt_lo"), edge("rt_hi")) {
        let (a, b) = (f.x(a.max(lo)), f.x(b.min(hi)));
        if b > a {
            o.t("<rect y=\"8\" height=\"138\" fill=\"#1b6e3a\" fill-opacity=\"0.08\" x=\"")
                .n(Some(a), 1);
            o.t("\" width=\"").n(Some(b - a), 1).t("\"/>");
        }
    }
    for (k, (x, y)) in lines.iter().enumerate() {
        let kind = s.get(k).map_or("", |s| s.kind.as_str());
        path(o, &f, x, y, PAL[k % PAL.len()], widths(kind).0);
    }
    o.t("</svg><ul class=\"lg\">");
    for k in 0..lines.len() {
        let smp = s.get(k);
        let kind = smp.map_or("", |s| s.kind.as_str());
        key(o, PAL[k % PAL.len()], widths(kind).1);
        o.e(smp.map_or("", |s| s.file.as_str())).t(" · ").e(kind);
        if let Some(m) = smp.and_then(|s| s.time_min) {
            o.t(" · ").n(Some(m), 1).t(" min");
        }
        o.t("</li>");
    }
    o.t("</ul>");
}

fn pts(c: &Value) -> &[Value] {
    c.get("points").map_or(&[][..], Value::arr)
}

fn get(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::f64)
}

/// The kinetics of `measure` (`area` or `height`) of `kin-series/1`: per condition the normalised mean with its SD bar, the replicates as small marks
/// (hollow at 0 when absent), the line broken where a time has no mean.
pub(super) fn kinetics(o: &mut H, k: &Value, measure: &str) {
    let conds = k.get("conditions").map_or(&[][..], Value::arr);
    let Some((lo, hi)) = range(
        conds
            .iter()
            .flat_map(|c| pts(c).iter().filter_map(|p| get(p, "t"))),
    ) else {
        return;
    };
    let f = Frame::new(lo, hi, 1.1);
    f.open(o, "Kinetics, normalised", "min", measure, 0, 1);
    let norm = if measure == "area" {
        "area_norm"
    } else {
        "height_norm"
    };
    for (i, c) in conds.iter().enumerate() {
        let col = PAL[i % PAL.len()];
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for p in pts(c) {
            let t = get(p, "t").unwrap_or(f64::NAN);
            let m = p.get(measure);
            let mean = m.and_then(|m| get(m, "mean_norm"));
            x.push(t);
            y.push(mean.unwrap_or(f64::NAN));
            for r in p.get("replicates").map_or(&[][..], Value::arr) {
                let absent = r.get("state").and_then(Value::str) == Some("absent");
                let v = if absent { Some(0.0) } else { get(r, norm) };
                if let Some(v) = v.filter(|v| v.is_finite()) {
                    o.t("<circle r=\"2\" fill=\"")
                        .t(if absent { "none" } else { col })
                        .t("\" stroke=\"")
                        .t(col);
                    o.t("\" cx=\"")
                        .n(Some(f.x(t)), 1)
                        .t("\" cy=\"")
                        .n(Some(f.y(v)), 1)
                        .t("\"/>");
                }
            }
            if let Some(mn) = mean.filter(|v| v.is_finite()) {
                if let Some(sd) = m.and_then(|m| get(m, "sd_norm")) {
                    o.t("<path stroke=\"").t(col).t("\" d=\"M");
                    pt(o, f.x(t), f.y(mn - sd));
                    o.t("V").n(Some(f.y(mn + sd)), 1).t("\"/>");
                }
                o.t("<rect width=\"6\" height=\"6\" fill=\"")
                    .t(col)
                    .t("\" x=\"")
                    .n(Some(f.x(t) - 3.0), 1);
                o.t("\" y=\"").n(Some(f.y(mn) - 3.0), 1).t("\"/>");
            }
        }
        path(o, &f, &x, &y, col, PLAIN_W);
    }
    o.t("</svg><ul class=\"lg\">");
    for (i, c) in conds.iter().enumerate() {
        key(o, PAL[i % PAL.len()], KEY_W);
        o.e(c.get("condition").and_then(Value::str).unwrap_or(""))
            .t("</li>");
    }
    o.t("</ul>");
}

/// A stick spectrum (`mz`, `y`) scaled to its largest peak, the five largest labelled with their m/z.
pub(super) fn sticks(o: &mut H, sp: &Value) {
    let pairs: Vec<(f64, f64)> = floats(sp.get("mz"))
        .into_iter()
        .zip(floats(sp.get("y")))
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .collect();
    let Some((lo, hi)) = range(pairs.iter().map(|p| p.0)) else {
        o.t("<p class=\"m\">The spectrum has no peak.</p>");
        return;
    };
    let top = range(pairs.iter().map(|p| p.1)).map_or(0.0, |r| r.1);
    let pad = ((hi - lo) * 0.05).max(1.0);
    let f = Frame::new(lo - pad, hi + pad, top);
    f.open(o, "Spectrum", "m/z", "intensity", 1, 0);
    o.t("<path stroke=\"#1d2330\" d=\"");
    for (a, b) in &pairs {
        o.t("M");
        pt(o, f.x(*a), f.y(0.0));
        o.t("V").n(Some(f.y(*b)), 1);
    }
    o.t("\"/>");
    // the five largest peaks, labelled once each, largest first (ties: the lower m/z)
    let mut done: Vec<usize> = Vec::new();
    for _ in 0..pairs.len().min(5) {
        let mut best: Option<usize> = None;
        for (k, p) in pairs.iter().enumerate() {
            if !done.contains(&k)
                && best.is_none_or(|b| p.1 > pairs[b].1 || (p.1 == pairs[b].1 && p.0 < pairs[b].0))
            {
                best = Some(k);
            }
        }
        let Some(k) = best else { break };
        done.push(k);
        let (a, b) = pairs[k];
        o.t("<text text-anchor=\"middle\" x=\"")
            .n(Some(f.x(a)), 1)
            .t("\" y=\"")
            .n(Some((f.y(b) - 2.0).max(T + 6.0)), 1);
        o.t("\">").n(Some(a), 4).t("</text>");
    }
    o.t("</svg>");
}
