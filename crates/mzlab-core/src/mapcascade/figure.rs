//! The ridgeline of the map cascade as a figure scene (`figure_scene`), so the SVG is the same bytes on the site, in the app and in the CLI
//! (`api/mapcascade&fig=svg`, `trace cascade --figure`). Same layout as the page's canvas: lowest m/z at the bottom, one height scale, the m/z
//! on the left of each line, its height on the right, RT ticks below. Text is placed from an estimated glyph width (the scene has no anchors).

use crate::figure_scene::{Point, Primitive, Rgb, Scene, SceneError};

pub const WIDTH: u32 = 1100;
pub const HEIGHT: u32 = 760;
const INK: Rgb = [0x22, 0x22, 0x22];
const LINE: Rgb = [0x88, 0x88, 0x88];
const ACCENT: Rgb = [0x1f, 0x6f, 0xb2];
const SIZE: f64 = 12.0;
const SIDE: f64 = 78.0;
const TOP: f64 = 10.0;
const BOTTOM: f64 = 30.0;
const TICKS: usize = 6;

/// One channel of the cascade: its m/z, the height of its highest cell and its trace over the RT cells.
pub struct Ridge<'a> {
    pub mz: f64,
    pub height: f64,
    pub trace: &'a [f32],
}

/// What the figure needs of the route's answer.
pub struct Cascade<'a> {
    pub rt0: f64,
    pub rt1: f64,
    pub hr: bool,
    /// One byte per RT cell, non-zero where a scan fell; `None` draws every cell.
    pub sampled: Option<&'a [u8]>,
    pub ridges: &'a [Ridge<'a>],
}

/// The text `v` with three significant digits after the point, like the page's `toExponential(2)`.
fn exp2(v: f64) -> String {
    let s = format!("{v:.2e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

fn text_width(t: &str) -> f64 {
    t.chars().count() as f64 * SIZE * 0.56
}

/// The SVG of the cascade.
pub fn svg(c: &Cascade<'_>) -> Result<String, SceneError> {
    let (w, h) = (f64::from(WIDTH), f64::from(HEIGHT));
    let n = c.ridges.len();
    if n == 0 {
        return Err(SceneError::Empty);
    }
    let nrt = c.ridges[0].trace.len().max(1);
    let step = (h - TOP - BOTTOM) / (n as f64 + 0.6);
    let amp = step * 1.6;
    let top1 = c.ridges.iter().map(|r| r.height).fold(0.0, f64::max);
    let top1 = if top1 > 0.0 { top1 } else { 1.0 };
    let x = |i: usize| SIDE + (w - 2.0 * SIDE) * (i as f64 + 0.5) / nrt as f64;
    let dec = if c.hr { 4 } else { 1 };
    let axis = h - BOTTOM;
    // owned geometry first, then the primitives that borrow it
    let mut lines: Vec<(Vec<Point>, f64, Rgb)> =
        vec![(vec![(SIDE, axis), (w - SIDE, axis)], 1.0, LINE)];
    let mut dots: Vec<Point> = Vec::new();
    let mut texts: Vec<(Point, String, Rgb)> = Vec::new();
    for t in 0..=TICKS {
        let rt = c.rt0 + (c.rt1 - c.rt0) * t as f64 / TICKS as f64;
        let s = format!("{rt:.1}");
        texts.push((
            (
                SIDE + (w - 2.0 * SIDE) * t as f64 / TICKS as f64 - text_width(&s) / 2.0,
                axis + 16.0,
            ),
            s,
            INK,
        ));
    }
    let title = "Retention time (min)".to_string();
    texts.push((((w - text_width(&title)) / 2.0, h - 6.0), title, INK));
    for (k, r) in c.ridges.iter().enumerate() {
        let base = axis - k as f64 * step;
        let pts: Vec<Point> = r
            .trace
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                c.sampled
                    .is_none_or(|s| s.get(*i).copied().unwrap_or(0) != 0)
            })
            .map(|(i, &v)| (x(i), base - f64::from(v) / top1 * amp))
            .collect();
        match pts.len() {
            0 => {}
            1 => dots.push(pts[0]),
            _ => lines.push((pts, 1.2, ACCENT)),
        }
        lines.push((vec![(SIDE, base), (w - SIDE, base)], 0.5, LINE));
        let left = format!("{:.*}", dec, r.mz);
        texts.push(((SIDE - 6.0 - text_width(&left), base - 2.0), left, INK));
        texts.push(((w - SIDE + 6.0, base - 2.0), exp2(r.height), INK));
    }
    encode(&lines, &dots, &texts)
}

/// The scene of the collected lines, dots and labels, as SVG text.
fn encode(
    lines: &[(Vec<Point>, f64, Rgb)],
    dots: &[Point],
    texts: &[(Point, String, Rgb)],
) -> Result<String, SceneError> {
    let dot_lines: Vec<[Point; 2]> = dots
        .iter()
        .map(|&(px, py)| [(px - 1.5, py), (px + 1.5, py)])
        .collect();
    let mut prims: Vec<Primitive<'_>> = Vec::new();
    for (p, width, color) in lines {
        prims.push(Primitive::Polyline {
            points: p,
            width: *width,
            color: *color,
        });
    }
    for d in &dot_lines {
        prims.push(Primitive::Polyline {
            points: d,
            width: 3.0,
            color: ACCENT,
        });
    }
    for (at, t, color) in texts {
        prims.push(Primitive::Label {
            at: *at,
            text: t,
            size: SIZE,
            color: *color,
        });
    }
    let scene = Scene {
        width: WIDTH,
        height: HEIGHT,
        background: Some([255, 255, 255]),
        primitives: &prims,
    };
    crate::figure_svg::encode(&scene)
}

/// The figure of the picked columns of a row-major `nrt x nmz` grid: `centre(col)` is the m/z of a column, `rt` the span of the rows.
pub fn from_grid(
    m: &[f32],
    dims: (usize, usize),
    picks: &[super::Pick],
    centre: &dyn Fn(usize) -> f64,
    rt: (f64, f64),
    hr: bool,
    sampled: &[u8],
) -> Result<String, SceneError> {
    let (nrt, nmz) = dims;
    let traces: Vec<Vec<f32>> = picks
        .iter()
        .map(|p| (0..nrt).map(|i| m[i * nmz + p.col]).collect())
        .collect();
    let ridges: Vec<Ridge<'_>> = picks
        .iter()
        .zip(&traces)
        .map(|(p, t)| Ridge {
            mz: centre(p.col),
            height: f64::from(p.height),
            trace: t,
        })
        .collect();
    svg(&Cascade {
        rt0: rt.0,
        rt1: rt.1,
        hr,
        sampled: Some(sampled),
        ridges: &ridges,
    })
}

#[cfg(test)]
#[path = "figure_tests.rs"]
mod tests;
