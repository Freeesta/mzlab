//! The `estimate` member of a proposal of `param-proposal/1`: the same step parameter as measured on the files by `estimate` (`estimate/1`, `params`), quoted
//! as the evidence next to the number of the rule. Neither number replaces the other; used by `params_rules::propose_with`.

use mzlab_core::json::Value;

/// The members of the `estimate/1` entry of `params` that is the same step parameter, or `None`.
fn quoted(estimate: &Value, step: &str, name: &str) -> Option<Value> {
    let hit = estimate
        .get("params")
        .map_or(&[][..], Value::arr)
        .iter()
        .find(|p| {
            p.get("step").and_then(Value::str) == step.split('@').next()
                && p.get("param").and_then(Value::str) == Some(name)
        })?;
    let keep = [
        "from", "value", "unit", "files", "min", "max", "points", "rule",
    ];
    Some(Value::Obj(
        keep.iter()
            .filter_map(|k| Some((k.to_string(), hit.get(k)?.clone())))
            .collect(),
    ))
}

/// Adds `estimate` to every proposal (not an algorithm parameter: `estimate` has none) that is also a parameter of `estimate`; `Value::Null` adds nothing.
pub(crate) fn attach(proposals: &mut [Value], estimate: &Value) {
    for p in proposals {
        let (Some(step), Some(name)) = (
            p.get("step").and_then(Value::str),
            p.get("name").and_then(Value::str),
        ) else {
            continue;
        };
        let plain = p.get("algorithm").is_none();
        if let (true, Some(q), Value::Obj(items)) = (plain, quoted(estimate, step, name), p) {
            items.push(("estimate".into(), q));
        }
    }
}
