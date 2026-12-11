//! The standards table of a calibration line (`quant.curve@1`, `sample,concentration,unit,role`) written from a `samples/1` document, so the
//! roles and concentrations the user set in the sample table are the ones the line uses: no second table to keep in step with the first.
//! The rows are the sample names of the peak table, paired with the files of the document (exact name first, then without the extension).

use super::order::pair;
use super::Sample;
use crate::error::Result;

/// The header of the table (`curve_read::parse_standards` reads it).
pub const HEAD: &str = "sample,concentration,unit,role\n";

/// The curve role of a sample-table role: `std` and `calibration` are the standards, `qc` and `blank` keep theirs, every other role is a sample.
/// A standard without a concentration cannot be a point of the line, so it is a sample (the curve says so in its log, `not_in_standards`).
fn role(s: &Sample) -> &'static str {
    match s.kind.as_str() {
        "std" | "calibration" if s.conc.is_some() => "standard",
        "qc" => "qc",
        "blank" => "blank",
        _ => "sample",
    }
}

/// A CSV cell: quoted when it holds a comma, a quote or a line break.
fn cell(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// The table for the sample names `names` of a peak table (each name once, in the order given): a name no file of `samples` matches has no row,
/// so the line treats it as an unknown and logs it (`treated_as_sample`, `not_in_standards`).
pub fn standards_csv(samples: &[Sample], names: &[String]) -> Result<String> {
    let files: Vec<String> = samples
        .iter()
        .map(|s| super::order::base(&s.file).to_string())
        .collect();
    let (pick, _) = pair(&files, names);
    let mut out = String::from(HEAD);
    for (n, k) in names.iter().zip(pick) {
        let Some(s) = samples.get(k) else { continue };
        let conc = s.conc.map(|c| format!("{c}")).unwrap_or_default();
        let unit = s.unit.as_deref().unwrap_or("");
        out.push_str(&format!("{},{conc},{},{}\n", cell(n), cell(unit), role(s)));
    }
    Ok(out)
}
