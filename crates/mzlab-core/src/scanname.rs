//! The maker's name of the experiment of a scan, as the instrument software calls it: SCIEX `Q1 MS`, `EMS`, `EPI`; Thermo `Full ms`,
//! `SIM ms`; Agilent `Scan`, `Product Ion`; Bruker `TOF MS`, `PASEF`; Shimadzu `Q1 Scan`. Read from the scan-type tag of the scan table or
//! from the filter text; `None` when the file does not name it (Waters functions, a plain mzML), so the page shows only the generic kind.

use crate::idxread::Scan;

/// The Thermo scan types of a filter string (`FTMS + p ESI Full ms [..]`): the word, then its `ms`, `ms2`, `msx`, `pr`, `cnl` words.
const THERMO: [&str; 7] = ["Full", "SIM", "SRM", "CRM", "Z", "Q1MS", "Q3MS"];
/// At most this many names per item: a list longer than that says nothing on one line.
const MAX: usize = 6;

/// The Analyst name of a SCIEX scan-type tag (`idxread::KINDS`).
fn sciex(tag: &str) -> &'static str {
    match tag {
        "Q1" => "Q1 MS",
        "PI" => "Product Ion",
        "EMS" => "EMS",
        "EPI" => "EPI",
        "MS3" => "MS3",
        "PREC" => "Precursor Ion",
        "NL" => "Neutral Loss",
        "NG" => "Neutral Gain",
        "EMC" => "EMC",
        "TDF" => "TDF",
        "ER" => "ER",
        _ => "",
    }
}

/// The maker's name in a filter text, `None` when the text is not one a reader of a known maker writes.
pub fn from_filter(f: &str) -> Option<String> {
    let f = f.trim();
    // Agilent (`agilent::run::filter_of`): `Scan`, `SIM 123.1,..`, `MRM`, `Product ion`; a GC run starts with `EI `
    let a = f.strip_prefix("EI ").unwrap_or(f);
    match a {
        "Scan" | "MRM" => return Some(a.into()),
        "Product ion" => return Some("Product Ion".into()),
        _ if a.starts_with("SIM ") && !a.contains(" ms") => return Some("SIM".into()),
        _ => {}
    }
    let w: Vec<&str> = f.split_whitespace().collect();
    // Bruker (`bruker::spectra`): `TOF MS`, `TOF MS2 ..`, `TOF PASEF MS2 ..`, `TOF diaPASEF MS2 ..`, `TOF PRM MS2 ..`
    if let ["TOF", second, ..] = w.as_slice() {
        return Some(match *second {
            "MS" => "TOF MS".into(),
            "MS2" => "TOF MS2".into(),
            k => (*k).to_string(),
        });
    }
    // Shimadzu (`shimadzu::load`): `Q1 event 2 scan`, `Q1 event 2 SIM`, GC `EI scan`
    if let [q, "event", _, t] = w.as_slice() {
        return Some(format!("{q} {}", if *t == "SIM" { "SIM" } else { "Scan" }));
    }
    if let ["EI", t] = w.as_slice() {
        return Some(if *t == "SIM" { "SIM" } else { "Scan" }.into());
    }
    // Thermo: the scan-type word and the stage words that follow it
    let i = w.iter().position(|x| THERMO.contains(x))?;
    let tail = w[i + 1..]
        .iter()
        .take_while(|x| {
            let l = x.to_ascii_lowercase();
            l == "msx"
                || l == "pr"
                || l == "cnl"
                || l == "cng"
                || (l.starts_with("ms") && l[2..].bytes().all(|b| b.is_ascii_digit()))
        })
        .take(2);
    Some(
        std::iter::once(w[i])
            .chain(tail.copied())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The maker's name of one scan: the SCIEX experiment first (the file names it), then the filter text, then the special kind of the scan.
pub fn of_scan(s: &Scan) -> Option<String> {
    if let Some(t) = s.scan_type() {
        return Some(sciex(t).to_string()).filter(|n| !n.is_empty());
    }
    from_filter(&s.filter).or_else(|| {
        s.kind_name()
            .map(sciex)
            .filter(|n| !n.is_empty())
            .map(String::from)
    })
}

/// The distinct maker's names of `scans`, in the order they first appear, at most `MAX`; scans with the filter and tag of the one
/// before are not read again (a run repeats a handful of them).
pub fn names<'a>(scans: impl IntoIterator<Item = &'a Scan>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut last: Option<(&str, u8)> = None;
    for s in scans {
        if last == Some((s.filter.as_str(), s.kind)) {
            continue;
        }
        last = Some((s.filter.as_str(), s.kind));
        if let Some(n) = of_scan(s)
            && !out.contains(&n)
        {
            out.push(n);
            if out.len() == MAX {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
