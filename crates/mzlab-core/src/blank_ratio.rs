//! Sample against procedural blanks over the same RT bounds: one area for the sample and one per blank, all with the same baseline, and the
//! ratio sample/blank. No subtraction: the traces and their integration stay as they are. A blank that is missing, damaged or has an area
//! of zero or less gives no ratio, with the reason; a high ratio is a measure, never a proof of identity.
//! `mzlab-cli peak ratio` prints this JSON; the page reads the same text.

use crate::baseline::{peak_area, Baseline};

/// A trace to compare: a name and its points (RT in min, intensity in counts).
pub struct Named<'a> {
    pub name: &'a str,
    pub rt: &'a [f64],
    pub y: &'a [f64],
}

fn esc(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => "\\\"".chars().collect::<Vec<_>>(),
            '\\' => "\\\\".chars().collect(),
            c if (c as u32) < 0x20 => format!("\\u{:04x}", c as u32).chars().collect(),
            c => vec![c],
        })
        .collect()
}

/// Area (counts x s) of `t` between `a` and `b`; the reason when it cannot be measured.
fn area_of(t: &Named, a: f64, b: f64, base: Baseline) -> Result<f64, &'static str> {
    if t.rt.is_empty() || t.y.is_empty() {
        return Err("empty");
    }
    match peak_area(t.rt, t.y, a, b, base) {
        Some([area, ..]) if area.is_finite() => Ok(area),
        _ => Err("invalid"),
    }
}

/// `{"schema":"blank-ratio/1","from","to","baseline","sample":{"name","area"|"reason"},"blanks":[{"name","area","ratio"|"reason"}],"note"}`. `Edges` is not a
/// fixed line: the caller passes `zero` or a `line`, and `None` comes back for `Edges` or a bound that is not finite.
pub fn blank_ratio_json(
    sample: &Named,
    blanks: &[Named],
    a: f64,
    b: f64,
    base: Baseline,
) -> Option<String> {
    if !a.is_finite() || !b.is_finite() || matches!(base, Baseline::Edges) {
        return None;
    }
    let s = area_of(sample, a, b, base);
    let mut rows = Vec::new();
    for t in blanks {
        let r = area_of(t, a, b, base);
        let tail = match (&s, &r) {
            (_, Err(why)) => format!("\"reason\":\"blank {why}\""),
            (Ok(_), Ok(v)) if *v <= 0.0 => "\"reason\":\"blank area is zero or below\"".to_string(),
            (Err(_), Ok(_)) => "\"reason\":\"sample unavailable\"".to_string(),
            (Ok(sv), Ok(v)) => {
                let q = sv / v;
                if q.is_finite() {
                    format!("\"ratio\":{q}")
                } else {
                    "\"reason\":\"ratio overflows\"".to_string()
                }
            }
        };
        let area = r.map_or(String::new(), |v| format!(",\"area\":{v}"));
        rows.push(format!("{{\"name\":\"{}\"{area},{tail}}}", esc(t.name)));
    }
    let sj = match s {
        Ok(v) => format!("\"area\":{v}"),
        Err(why) => format!("\"reason\":\"sample {why}\""),
    };
    Some(format!(
        "{{\"schema\":\"blank-ratio/1\",\"from\":{a},\"to\":{b},\"baseline\":\"{}\",\"sample\":{{\"name\":\"{}\",{sj}}},\"blanks\":[{}],\"note\":\"ratio only; not an identity test\"}}",
        base.name(),
        esc(sample.name),
        rows.join(",")
    ))
}

#[cfg(test)]
#[path = "blank_ratio_tests.rs"]
mod tests;
