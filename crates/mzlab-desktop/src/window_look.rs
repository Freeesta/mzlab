//! The look the window has before the page paints: its background colour and its light/dark theme, kept in `look.json` of the data folder.
//! The page sends the colour it really shows (every theme and tone, computed in the page), the next start builds the window with it, so the first
//! frame is never white in a dark theme or dark in a light one. Pure rules and file: the window calls are in `main.rs`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const FILE: &str = "look.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub rgb: [u8; 3],
    pub dark: bool,
}

/// A CSS colour as the page reports it: `rgb(r, g, b)`, `rgba(r, g, b, a)` or `#rrggbb`. A transparent or unreadable colour gives `None`
/// (the window keeps its last look). Dark means a relative luminance under one half.
pub fn parse(css: &str) -> Option<Look> {
    let s = css.trim().to_ascii_lowercase();
    let rgb = if let Some(h) = s.strip_prefix('#') {
        (h.len() == 6 && h.is_ascii()).then(|| {
            let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
            Some([v(0)?, v(2)?, v(4)?])
        })??
    } else {
        let body = s
            .strip_prefix("rgba(")
            .or_else(|| s.strip_prefix("rgb("))?
            .strip_suffix(')')?;
        let p: Vec<&str> = body
            .split(|c| c == ',' || c == ' ' || c == '/')
            .filter(|x| !x.is_empty())
            .collect();
        if p.len() < 3
            || p.get(3)
                .is_some_and(|a| a.parse::<f64>().map_or(true, |a| a < 1.0))
        {
            return None;
        }
        let ch = |x: &str| {
            x.parse::<f64>()
                .ok()
                .filter(|v| (0.0..=255.0).contains(v))
                .map(|v| v.round() as u8)
        };
        [ch(p[0])?, ch(p[1])?, ch(p[2])?]
    };
    let lum = 0.2126 * f64::from(rgb[0]) + 0.7152 * f64::from(rgb[1]) + 0.0722 * f64::from(rgb[2]);
    Some(Look {
        rgb,
        dark: lum < 127.5,
    })
}

/// The kept look; `None` at the first start or when the file is damaged.
pub fn read(data_dir: &Path) -> Option<Look> {
    serde_json::from_str(&fs::read_to_string(data_dir.join(FILE)).ok()?).ok()
}

/// Written beside and renamed: a crash in the middle leaves the old file.
pub fn write(data_dir: &Path, look: &Look) -> std::io::Result<()> {
    let tmp = data_dir.join("look.json.part");
    fs::write(&tmp, serde_json::to_vec(look)?)?;
    fs::rename(&tmp, data_dir.join(FILE))
}

#[cfg(test)]
#[path = "window_look_tests.rs"]
mod tests;
