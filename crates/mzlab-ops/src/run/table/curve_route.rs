//! `quant.curve@1` as one JSON answer: the route of the Calibration view of the Data tab (`lr_curve` in the app, `quan_curve` of the `flowcal`
//! .wasm in the site) and the answer of `flow_curve`. The texts are `curve::curve_text`, the function `flow run` calls: the same bytes everywhere.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::{parse, Out, Value};

use super::curve::curve_text;

/// `{"calibration": <calibration/1 text>, "concentrations": <the CSV>, "warnings": [<warn.* keys>]}`.
pub fn answer(params: &[(String, Value)], responses: &[u8], standards: &[u8]) -> Result<String> {
    let (json, csv, warnings) = curve_text(params, responses, standards)?;
    let mut o = Out::default();
    o.raw("{\"calibration\":").str(&json);
    o.raw(",\"concentrations\":").str(&csv);
    o.raw(",\"warnings\":[");
    for (k, w) in warnings.iter().enumerate() {
        if k > 0 {
            o.raw(",");
        }
        o.str(w);
    }
    o.raw("]}");
    Ok(o.0)
}

/// The body `{"params": {...}, "responses": "<peak table CSV>", "standards": "<standards CSV or samples/1 text>"}`; `params` may be left out.
pub fn route(body: &str) -> Result<String> {
    let v = parse(body.as_bytes())?;
    let text = |k: &'static str, key: &'static str| {
        let missing = || Error::new(key).with("detail", "missing");
        v.get(k).and_then(|x| x.str()).ok_or_else(missing)
    };
    let params = match v.get("params") {
        Some(Value::Obj(o)) => o.clone(),
        _ => Vec::new(),
    };
    let responses = text("responses", "err.flow.curve.responses")?;
    let standards = text("standards", "err.flow.curve.standards")?;
    answer(&params, responses.as_bytes(), standards.as_bytes())
}
