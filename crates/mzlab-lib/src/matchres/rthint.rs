//! The retention hint of a library candidate: the difference between the retention time of the query and that of the library spectrum.
//! It is shown only when both sides state the same chromatography; otherwise the result says why there is none. It never filters or reorders a candidate.

use super::*;

/// Why a library has, or has no, retention hint for this query.
pub(super) fn status(query_rt: Option<f64>, query_chrom: &str, lib_chrom: &str) -> &'static str {
    let (q, l) = (query_chrom.trim(), lib_chrom.trim());
    if query_rt.is_none() || q.is_empty() {
        "query_unstated"
    } else if l.is_empty() {
        "library_unstated"
    } else if q.eq_ignore_ascii_case(l) {
        "comparable"
    } else {
        "different"
    }
}

/// Query minus library retention time (minutes) when the library is comparable and the spectrum has a retention time.
pub(super) fn delta<S: Source>(
    set: &LibSet<S>,
    p: &MatchParams,
    hints: &[&'static str],
    lib: u16,
    index: u32,
) -> Option<f64> {
    if hints.get(lib as usize) != Some(&"comparable") {
        return None;
    }
    let rt = set.lib(lib as usize)?.rec(index).ok()?.rt_min()?;
    p.rt.map(|q| q - rt)
}
