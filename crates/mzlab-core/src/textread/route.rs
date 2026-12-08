//! The `api/read` route: `{"text", "hr"?, "pol"?, "want"?, "ans"?}` in, the `read/1` document out. The site (`.wasm`), the app and `mzlab-cli ion read` call it.

use super::{bad_input, read, to_json, Ctx, KINDS};
use crate::error::Result;
use crate::json::parse;

/// `hr` (default false), `pol` (+1, -1 or 0, default 0), `want` (kinds, default every kind) and `ans` (the value of `Ans`) are the context of the field.
pub fn route(input: &str) -> Result<String> {
    let v = parse(input.as_bytes()).map_err(|_| bad_input("not JSON"))?;
    let text = v
        .get("text")
        .and_then(|t| t.str())
        .ok_or_else(|| bad_input("text"))?;
    let mut ctx = Ctx {
        hr: v.get("hr").and_then(|x| x.bool()).unwrap_or(false),
        ans: v.get("ans").and_then(|x| x.f64()),
        ..Ctx::default()
    };
    if let Some(p) = v.get("pol") {
        ctx.pol = match p.f64() {
            Some(x) if x == 0.0 || x == 1.0 || x == -1.0 => x as i8,
            _ => return Err(bad_input("pol")),
        };
    }
    if let Some(w) = v.get("want") {
        for k in w.arr() {
            let k = k.str().ok_or_else(|| bad_input("want"))?;
            if !KINDS.contains(&k) {
                return Err(crate::error::Error::new("err.read.want").with("kind", k));
            }
            ctx.want.push(k.to_string());
        }
    }
    Ok(to_json(text, &ctx, &read(text, &ctx)))
}
