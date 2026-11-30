//! The value states a statistic accepted (AU-3): the `states` parameter of `table.stats` and `quant.curve`, and the list the `prov/1` activity records for
//! them. A step that reads one state only through its own rule has its default here; the engine of each step and the record read the same function, so
//! the site, the app and the CLI write the same words.

use crate::json::Value;
use crate::value_word::STATES;

/// The steps that take a `states` parameter and the states they accept without one (their behaviour before the parameter existed): `table.stats` uses
/// the area of every cell of the table, `quant.curve` the peaks that were found (`peak` = `ok` or `edge`, state `detected`).
const DEFAULTS: [(&str, &[&str]); 2] = [
    (
        "table.stats",
        &["detected", "forced", "filled", "absent", "na"],
    ),
    ("quant.curve", &["detected"]),
];

/// The words of a `states` list (separated by `,`, `;`, `|` or spaces) in the order of the vocabulary, each once; `Err(word)` for the first word that is
/// not a state. An empty list is an error too (`Err("")`): a statistic that accepts nothing has no input.
pub fn parse(list: &str) -> Result<Vec<&'static str>, String> {
    let mut on = [false; STATES.len()];
    let mut any = false;
    for w in list.split([',', ';', '|', ' ']).filter(|w| !w.is_empty()) {
        match STATES.iter().position(|s| *s == w) {
            Some(i) => on[i] = true,
            None => return Err(w.to_string()),
        }
        any = true;
    }
    if !any {
        return Err(String::new());
    }
    Ok(STATES
        .iter()
        .zip(on)
        .filter(|(_, o)| *o)
        .map(|(s, _)| *s)
        .collect())
}

/// The states `step` accepts under `params`: the `states` parameter when it is given and valid, else the default of the step; `None` for a step that has
/// no such parameter. An invalid list is refused by the step itself, so the record falls back to the default and never invents a word.
pub fn accepted(step: &str, params: &[(String, Value)]) -> Option<Vec<&'static str>> {
    let default = DEFAULTS.iter().find(|(id, _)| *id == step)?.1;
    let given = params.iter().find(|(k, _)| k == "states");
    match given.and_then(|(_, v)| v.str()).map(parse) {
        Some(Ok(list)) => Some(list),
        _ => Some(default.to_vec()),
    }
}

/// The default list of `step` as the text of the parameter (`detected,forced,...`), for the step documentation.
pub fn default_text(step: &str) -> Option<String> {
    DEFAULTS
        .iter()
        .find(|(id, _)| *id == step)
        .map(|(_, d)| d.join(","))
}
