//! The observed M+2/M of the parent for the formula filter: read from a `raw-isotopes/1` record (`raw isotopes`), the first result with a counted R2. The value
//! becomes `m2_ref`; the file and the sigma of the record go to `HypoParams::m2_obs` and from there to the `filter` block of the registry.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::parse;

use super::HypoParams;

/// Where an observed `m2_ref` came from: the file of the record's result and the sigma of R2.
#[derive(Debug, Clone, PartialEq)]
pub struct M2Obs {
    pub file: String,
    pub sigma: Option<f64>,
}

/// Sets `m2_ref` and `m2_obs` of `p` from the records `texts` (none: `p` unchanged). A typed `m2_ref` as well is a conflict, never a silent choice.
pub fn apply(p: &mut HypoParams, texts: &[&[u8]]) -> Result<()> {
    if texts.is_empty() {
        return Ok(());
    }
    if p.m2_ref.is_some() || texts.len() > 1 {
        return Err(Error::new("error.hypo.m2Both"));
    }
    let bad = || Error::new("error.hypo.m2Record");
    let doc = parse(texts[0]).map_err(|_| bad())?;
    if doc.get("schema").and_then(|v| v.str()) != Some("raw-isotopes/1") {
        return Err(bad());
    }
    for r in doc.get("results").map_or(&[][..], |v| v.arr()) {
        let Some(r2) = r.get("observed").and_then(|o| o.get("r2")) else {
            continue;
        };
        let Some(v) = r2.get("r").and_then(|v| v.f64()) else {
            continue;
        };
        p.m2_ref = Some(v);
        p.m2_obs = Some(M2Obs {
            file: r
                .get("file")
                .and_then(|f| f.str())
                .unwrap_or("")
                .to_string(),
            sigma: r2.get("sigma").and_then(|s| s.f64()),
        });
        return Ok(());
    }
    Err(bad())
}
