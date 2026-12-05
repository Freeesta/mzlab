//! `spectrum-export-options/1`: what the export dialog offers before a file is written, from the engine's tables so the site, the app and the CLI offer the same:
//! the formats, the adducts a file can name and the MassBank instrument type (`AC$INSTRUMENT_TYPE`) that the analyzers of the mzML suggest (the user can change it).

use super::{ADDUCTS, FORMATS};
use mzlab_core::error::Result;
use mzlab_core::json::{parse, Out, Value};

/// The MassBank instrument type the analyzers named in the mzML suggest; `LC-ESI-` (to be completed by the user) when none is known.
pub fn instrument_type(analyzers: &[String]) -> &'static str {
    let a = analyzers.join(" ").to_lowercase();
    let has = |x: &str| a.contains(x);
    let q = has("quadrupole") || has("q-") || a == "q";
    if has("orbitrap") || has("fourier") {
        if q {
            "LC-ESI-QFT"
        } else {
            "LC-ESI-ITFT"
        }
    } else if has("time-of-flight") || has("tof") {
        "LC-ESI-QTOF"
    } else if has("ion trap") {
        "LC-ESI-IT"
    } else {
        "LC-ESI-"
    }
}

fn list(o: &mut Out, items: &[&str]) {
    o.raw("[");
    for (i, x) in items.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" }).str(x);
    }
    o.raw("]");
}

/// The document for the analyzers of a file (a JSON list of names; `null` or `[]` when unknown).
pub fn options_text(analyzers_json: &str) -> Result<String> {
    let v = parse(analyzers_json.as_bytes())?;
    let names: Vec<String> = v
        .arr()
        .iter()
        .filter_map(Value::str)
        .map(str::to_string)
        .collect();
    Ok(options_for(&names))
}

/// `options_text` for names already read (the CLI reads them from the file).
pub fn options_for(analyzers: &[String]) -> String {
    let mut o = Out::default();
    o.raw("{\"schema\":\"spectrum-export-options/1\",\"formats\":");
    list(&mut o, &FORMATS);
    o.raw(",\"adducts\":");
    list(&mut o, &ADDUCTS);
    o.raw(",\"analyzers\":");
    list(
        &mut o,
        &analyzers.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    o.raw(",\"instrument_type\":")
        .str(instrument_type(analyzers));
    o.raw("}").0.clone()
}
