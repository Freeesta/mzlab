//! Polymer series in a query spectrum (CONT-POLYMER, #5927): peaks spaced by the repeat unit of a common polymer (PEG 44.0262 Da, PPG, PTMEG, PDMS)
//! say «polymer series», the usual background of an ESI source. Only a flag on the result: no compound is hidden, moved or scored differently.
//!
//! Request key `polymers`: `true` turns it on (off by default, so a result without it keeps its bytes); `polymer_steps` is the shortest chain, in steps (default 2, at least 1).
//! Answer: `"polymer":{"unit","name","delta","steps","mz":[...]}` of the longest chain, written before `"query"`; absent when no chain reaches the length.

use serde_json::Value;

use super::MatchResult;

/// `(name, unit formula, monoisotopic mass of the unit)`: the units that make a series of the background. The order breaks a tie between chains of equal length.
const UNITS: &[(&str, &str, f64)] = &[
    ("PEG", "C2H4O", 44.026215),
    ("PPG", "C3H6O", 58.041865),
    ("PTMEG", "C4H8O", 72.057515),
    ("PDMS", "C2H6OSi", 74.018797),
];

/// Weakest peak taken into a chain, as a fraction of the base peak: noise does not make a series.
const MIN_REL: f64 = 0.01;

/// The longest chain of one unit found in a query.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub name: &'static str,
    pub unit: &'static str,
    pub delta: f64,
    pub steps: usize,
    pub mz: Vec<f64>,
}

/// The shortest chain asked for, or `None` when the request does not turn the flag on.
pub fn parse(v: &Value) -> Option<usize> {
    if !v.get("polymers").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let n = v
        .get("polymer_steps")
        .and_then(Value::as_f64)
        .unwrap_or(2.0);
    Some(n.max(1.0) as usize)
}

/// The longest chain of a unit over the peaks (sorted by m/z, as the engine cleans them); the window is 5 mDa at high resolution and 0.3 Da otherwise.
pub fn detect(mz: &[f64], it: &[f64], hr: bool, min_steps: usize) -> Option<Series> {
    let tol = if hr { 0.005 } else { 0.3 };
    let peaks: Vec<f64> = mz
        .iter()
        .zip(it)
        .filter(|(_, i)| **i >= MIN_REL)
        .map(|(m, _)| *m)
        .collect();
    let mut best: Option<Series> = None;
    for &(name, unit, delta) in UNITS {
        // chain[i] = (steps, previous peak) of the longest chain that ends at peak i
        let mut chain: Vec<(usize, Option<usize>)> = vec![(0, None); peaks.len()];
        for i in 0..peaks.len() {
            for j in (0..i).rev() {
                let d = peaks[i] - peaks[j];
                if d > delta + tol {
                    break;
                }
                if (d - delta).abs() <= tol && chain[j].0 + 1 > chain[i].0 {
                    chain[i] = (chain[j].0 + 1, Some(j));
                }
            }
        }
        let Some((end, &(steps, _))) = chain
            .iter()
            .enumerate()
            .max_by_key(|(i, c)| (c.0, std::cmp::Reverse(*i)))
        else {
            continue;
        };
        if steps < min_steps || best.as_ref().is_some_and(|b| b.steps >= steps) {
            continue;
        }
        let mut at = Some(end);
        let mut found = Vec::new();
        while let Some(k) = at {
            found.push(peaks[k]);
            at = chain[k].1;
        }
        found.reverse();
        best = Some(Series {
            name,
            unit,
            delta,
            steps,
            mz: found,
        });
    }
    best
}

/// Sets the series of the query on `res` when the request asks for it.
pub fn tag(res: &mut MatchResult, min_steps: usize) {
    res.polymer = detect(&res.query_mz, &res.query_it, res.hr, min_steps);
}

/// `,"polymer":{...}` written before `"query"`; empty when there is no series.
pub fn json(s: &Option<Series>) -> String {
    let Some(s) = s else { return String::new() };
    let mz =
        s.mz.iter()
            .map(|m| format!("{m}"))
            .collect::<Vec<_>>()
            .join(",");
    format!(
        ",\"polymer\":{{\"name\":\"{}\",\"unit\":\"{}\",\"delta\":{},\"steps\":{},\"mz\":[{mz}]}}",
        s.name, s.unit, s.delta, s.steps
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_peg_ladder_is_found_with_its_steps() {
        let mz = [100.0, 133.0, 177.026215, 221.05243, 265.078645, 300.0];
        let it = [0.3; 6];
        let s = detect(&mz, &it, true, 2).expect("series");
        assert_eq!((s.name, s.steps), ("PEG", 3));
        assert_eq!(s.mz.len(), 4);
    }

    #[test]
    fn two_peaks_are_too_short_and_noise_peaks_do_not_count() {
        assert!(detect(&[100.0, 144.026215], &[1.0, 1.0], true, 2).is_none());
        assert!(detect(&[100.0, 144.026215, 188.05243], &[1.0, 0.001, 1.0], true, 2).is_none());
    }

    #[test]
    fn the_window_follows_the_resolution() {
        let mz = [100.0, 144.2, 188.4];
        assert!(detect(&mz, &[1.0; 3], true, 2).is_none());
        assert_eq!(
            detect(&mz, &[1.0; 3], false, 2).map(|s| s.name),
            Some("PEG")
        );
    }
}
