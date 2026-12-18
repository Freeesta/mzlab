//! Known-contaminant flag of a library match (CONT-MS2-TAG, #5238): a compound whose InChIKey14 is in the set the request carries says «common contaminant»
//! with its classes. Nothing is removed, reordered or scored differently; a compound outside the set is unchanged.
//!
//! Request key `contaminants`: `[["<InChIKey14>", ["<class>", ...]], ...]` (the `entries` of `contaminants/1`, `tools/genera_contaminanti.py`).
//! Answer: `"contaminant": {"classes": [...]}` on each compound in the set.

use std::collections::HashMap;

use serde_json::Value;

use super::MatchResult;

/// The skeletons of the request with their classes; empty when the request has none.
pub fn parse(v: &Value) -> Option<HashMap<String, Vec<String>>> {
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
    Some(set)
}

/// Marks the compounds of `res` that are in `set`.
pub fn tag(res: &mut MatchResult, set: &HashMap<String, Vec<String>>) {
    for c in &mut res.compounds {
        if let Some(classes) = set.get(&c.inchikey14) {
            c.contaminant = Some(classes.clone());
        }
    }
}

/// The compound member written after `"confidence":null`, with its leading comma: empty when the compound is not in the set.
pub fn json(classes: &Option<Vec<String>>) -> String {
    match classes {
        None => String::new(),
        Some(c) => format!(
            ",\"contaminant\":{{\"classes\":{}}}",
            serde_json::to_string(c).unwrap_or_else(|_| "[]".into())
        ),
    }
}
