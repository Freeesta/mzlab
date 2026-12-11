//! The recipe values that differ between two tables: each `name=value` line of the recipe text stored in a `.mzfeat` is opened into leaf paths
//! (`align.ion.ppm`), struct by struct, and the paths whose values differ are listed. A value that is not a struct (a list, `Some(..)`) stays whole.

/// The leaves of one value written by `{:?}`, with their paths under `path`.
fn leaves(path: &str, s: &str, out: &mut Vec<(String, String)>) {
    let s = s.trim();
    // `Name { a: 1, b: Other { .. } }`: a struct whose fields are opened one by one
    let open = s
        .find(" { ")
        .filter(|&i| s.ends_with('}') && s[..i].chars().all(|c| c.is_alphanumeric() || c == '_'));
    let Some(i) = open else {
        out.push((path.to_string(), s.to_string()));
        return;
    };
    let inner = &s[i + 3..s.len() - 1];
    let mut depth = 0i32;
    let mut quoted = false;
    let mut start = 0;
    let mut parts = Vec::new();
    for (k, c) in inner.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '{' | '[' | '(' if !quoted => depth += 1,
            '}' | ']' | ')' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                parts.push(&inner[start..k]);
                start = k + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    for part in parts
        .into_iter()
        .map(str::trim)
        .filter(|x| !x.is_empty() && *x != "..")
    {
        match part.split_once(": ") {
            Some((name, v)) => leaves(&format!("{path}.{name}"), v, out),
            None => out.push((path.to_string(), s.to_string())),
        }
    }
}

/// Every leaf of a recipe text, in order.
fn flat(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line.split_once('=') {
            Some((name, v)) if !name.contains(' ') => leaves(name, v, &mut out),
            _ => out.push((line.to_string(), String::new())),
        }
    }
    out
}

/// The paths whose values differ between recipe texts `a` and `b` (`None` = the path is absent on that side), in the order of A then of the paths
/// only B has. Empty when either text is empty: the table does not hold its recipe.
pub fn differ(a: &str, b: &str) -> Vec<(String, Option<String>, Option<String>)> {
    if a.trim().is_empty() || b.trim().is_empty() {
        return Vec::new();
    }
    let (fa, fb) = (flat(a), flat(b));
    let get =
        |f: &[(String, String)], k: &str| f.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let mut out = Vec::new();
    for (k, v) in &fa {
        let w = get(&fb, k);
        if w.as_deref() != Some(v.as_str()) {
            out.push((k.clone(), Some(v.clone()), w));
        }
    }
    for (k, v) in &fb {
        if get(&fa, k).is_none() {
            out.push((k.clone(), None, Some(v.clone())));
        }
    }
    out
}
