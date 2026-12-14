//! The standards table of a calibration line (`quant.curve@1`, `sample,concentration,unit,role`) written from a `samples/1` document, so the
//! roles and concentrations the user set in the sample table are the ones the line uses: no second table to keep in step with the first.
//! The rows are the sample names of the peak table, paired with the files of the document (exact name first, then without the extension).

use super::injections::{ambiguous_shortcut, match_injections};
use super::Sample;
use crate::error::Result;

/// Keep ambiguous labels unknown without losing the indices of unambiguous files.
fn match_files(samples: &[Sample], files: &[String]) -> Vec<Option<usize>> {
    let refs: Vec<_> = samples.iter().collect();
    let unique: Vec<_> = files
        .iter()
        .enumerate()
        .filter(|(_, name)| !ambiguous_shortcut(&refs, name))
        .collect();
    let keys: Vec<_> = unique
        .iter()
        .map(|(_, name)| (name.as_str(), None))
        .collect();
    let (indices, _) = match_injections(&refs, &keys);
    indices
        .into_iter()
        .map(|index| index.map(|i| unique[i].0))
        .collect()
}

/// The header of the table (`curve_read::parse_standards` reads it).
pub const HEAD: &str = "sample,concentration,unit,role\n";

/// The curve role of a sample-table role: `std` and `calibration` are the standards, `qc` and `blank` keep theirs, every other role is a sample.
/// A standard without a concentration cannot be a point of the line, so it is a sample (the curve says so in its log, `missing_concentration`).
fn role(s: &Sample) -> &'static str {
    match s.kind.as_str() {
        "std" | "calibration" if s.conc.is_some() => "standard",
        "qc" => "qc",
        "blank" => "blank",
        _ => "sample",
    }
}

/// At a record boundary the standards reader strips a BOM and skips comments.
fn cell(s: &str) -> String {
    let s = &*crate::csv_safe::text_cell(s);
    if s.starts_with(['#', '\u{feff}']) || s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// The table for the sample names `names` of a peak table (each name once, in the order given): a name no file of `samples` matches has no row,
/// so the line treats it as an unknown and logs it (`treated_as_sample`, `not_in_standards`).
pub fn standards_csv(samples: &[Sample], names: &[String]) -> Result<String> {
    Ok(standards_with_notes(samples, names).0)
}

/// Return the matched names of standards without concentrations for the calibration audit.
pub fn standards_with_notes(samples: &[Sample], names: &[String]) -> (String, Vec<String>) {
    let mut missing = Vec::new();
    let pick = match_files(samples, names);
    let mut matched = vec![None; names.len()];
    for (sample, index) in samples.iter().zip(pick) {
        if let Some(i) = index {
            matched[i] = Some(sample);
        }
    }
    let mut out = String::from(HEAD);
    for (n, sample) in names.iter().zip(matched) {
        let Some(s) = sample else { continue };
        if matches!(s.kind.as_str(), "std" | "calibration") && s.conc.is_none() {
            missing.push(n.clone());
        }
        let conc = s.conc.map(|c| format!("{c}")).unwrap_or_default();
        let unit = s.unit.as_deref().unwrap_or("");
        out.push_str(&format!("{},{conc},{},{}\n", cell(n), cell(unit), role(s)));
    }
    (out, missing)
}
