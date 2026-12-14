//! The standards table of a calibration line (`quant.curve@1`, `sample,concentration,unit,role`) written from a `samples/1` document, so the
//! roles and concentrations the user set in the sample table are the ones the line uses: no second table to keep in step with the first.
//! The rows are the sample names of the peak table, paired with the files of the document (exact name first, then without the extension).

use super::order::{base, stem};
use super::Sample;
use crate::error::Result;

/// Resolve explicit injections before plain filenames, then basenames and stems.
/// A literal filename can collide with a file@sub label. Leave both unmatched.
fn match_files(samples: &[Sample], files: &[String]) -> Vec<Option<usize>> {
    let mut used: Vec<_> = files
        .iter()
        .map(|name| {
            name.contains('@')
                && samples
                    .iter()
                    .any(|s| stem(&s.file).eq_ignore_ascii_case(stem(name)))
                && samples.iter().any(|s| {
                    !s.sub.is_empty()
                        && name
                            .strip_suffix(&s.sub)
                            .and_then(|v| v.strip_suffix('@'))
                            .is_some_and(|file| stem(file).eq_ignore_ascii_case(stem(&s.file)))
                })
        })
        .collect();
    let mut out = vec![None; samples.len()];
    for pass in (if samples.iter().all(|s| s.sub.is_empty()) {
        3
    } else {
        0
    })..6
    {
        let same = |name: &str, sample: &Sample| {
            let a = if pass >= 3 {
                name
            } else if sample.sub.is_empty() {
                return false;
            } else {
                let Some(file) = name
                    .strip_suffix(sample.sub.as_str())
                    .and_then(|v| v.strip_suffix('@'))
                else {
                    return false;
                };
                file
            };
            let b = sample.file.as_str();
            match pass % 3 {
                0 => a == b,
                1 => base(a) == base(b),
                _ => stem(a).eq_ignore_ascii_case(stem(b)),
            }
        };
        for (si, s) in samples.iter().enumerate() {
            if out[si].is_some() {
                continue;
            }
            let mut hits = files
                .iter()
                .enumerate()
                .filter(|(fi, f)| !used[*fi] && same(f, s));
            let Some((fi, file)) = hits.next() else {
                continue;
            };
            // A plain container must be unique even among injections already matched by suffix.
            if hits.next().is_none()
                && !samples
                    .iter()
                    .enumerate()
                    .any(|(i, x)| i != si && same(file, x))
            {
                used[fi] = true;
                out[si] = Some(fi);
            }
        }
    }
    out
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
