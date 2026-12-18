//! Known-contaminant flag of a library match (CONT-MS2-TAG, #5238): a compound whose InChIKey14 is in the set the request carries says «common contaminant»
//! with its classes. Nothing is removed, reordered or scored differently; a compound outside the set is unchanged.
//!
//! Request key `contaminants`: `[["<InChIKey14>", ["<class>", ...]], ...]` (the `entries` of `contaminants/1`, `tools/genera_contaminanti.py`).
//! Answer: `"contaminant": {"classes": [...], "level": "spectrum_matches" | "spectrum_differs"}` on each compound in the set. The level (#4996) is only in identity mode:
//! the best spectrum has an entropy of at least `contaminant_entropy_min` (default 0.75) and `contaminant_peaks_min` shared peaks (default 3). Scores, never a verdict;
//! «mass only» is a match of the lists by mass with no library hit, so it is not a level of a hit.

use std::collections::HashMap;

use serde_json::Value;

use super::MatchResult;

/// The set of the request and the cut of the level.
pub struct Contam {
    set: HashMap<String, Vec<String>>,
    ent_min: f64,
    peaks_min: usize,
}

/// What a compound in the set carries: its classes and, in identity mode, the level of its best spectrum.
#[derive(Debug, Clone, PartialEq)]
pub struct Flag {
    pub classes: Vec<String>,
    pub level: Option<&'static str>,
}

/// The request's set with its cut; `None` when the request has no `contaminants`.
pub fn parse(v: &Value) -> Option<Contam> {
    let rows = v.get("contaminants")?.as_array()?;
    let mut set = HashMap::with_capacity(rows.len());
    for r in rows {
        let Some(key) = r.get(0).and_then(Value::as_str).filter(|k| k.len() == 14) else {
            continue;
        };
        let classes = r
            .get(1)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        set.insert(key.to_string(), classes);
    }
    let num = |k: &str, d: f64| {
        v.get(k)
            .and_then(Value::as_f64)
            .filter(|x| *x >= 0.0)
            .unwrap_or(d)
    };
    Some(Contam {
        set,
        ent_min: num("contaminant_entropy_min", 0.75),
        peaks_min: num("contaminant_peaks_min", 3.0) as usize,
    })
}

/// Marks the compounds of `res` that are in the set; `identity` is false for an analogue or EI search, where the spectrum is not an identity match and no level is given.
pub fn tag(res: &mut MatchResult, c: &Contam, identity: bool) {
    for x in &mut res.compounds {
        if let Some(classes) = c.set.get(&x.inchikey14) {
            let level = x.spectra.first().filter(|_| identity).map(|b| {
                if b.entropy >= c.ent_min && b.matched >= c.peaks_min {
                    "spectrum_matches"
                } else {
                    "spectrum_differs"
                }
            });
            x.contaminant = Some(Flag {
                classes: classes.clone(),
                level,
            });
        }
    }
}

/// The compound member written after `"confidence":null`, with its leading comma: empty when the compound is not in the set.
pub fn json(flag: &Option<Flag>) -> String {
    match flag {
        None => String::new(),
        Some(f) => {
            let level = f
                .level
                .map(|l| format!(",\"level\":\"{l}\""))
                .unwrap_or_default();
            format!(
                ",\"contaminant\":{{\"classes\":{}{level}}}",
                serde_json::to_string(&f.classes).unwrap_or_else(|_| "[]".into())
            )
        }
    }
}
