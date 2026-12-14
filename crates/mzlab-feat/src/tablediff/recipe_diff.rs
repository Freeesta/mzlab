//! The recipe values that differ between two tables: each `name=value` line of the recipe text stored in a `.mzfeat` is opened into leaf paths
//! (`align.ion.ppm`), struct by struct, and the paths whose values differ are listed. A value that is not a struct (a list, `Some(..)`) stays whole.

/// The leaves of one value written by `{:?}`, with their paths under `path`.
fn leaves(remaining: usize, path: &str, s: &str, out: &mut Vec<(String, String)>) {
    let s = s.trim();
    // Keep unusually deep settings as one value, so changes remain visible.
    if remaining == 0 {
        out.push((path.to_owned(), s.to_owned()));
        return;
    }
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
            Some((name, v)) => leaves(remaining - 1, &format!("{path}.{name}"), v, out),
            None => out.push((path.to_string(), s.to_string())),
        }
    }
}

/// Every leaf of a recipe text, in order.
fn flat(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line.split_once('=') {
            Some((name, v)) if !name.contains(' ') => leaves(32, name, v, &mut out),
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
    let index = |rows: &[(String, String)]| {
        use crate::sortc::SortC;
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sortc_by(|&i, &j| rows[i].0.cmp(&rows[j].0).then(i.cmp(&j)));
        order
    };
    let first = |rows: &[(String, String)], order: &[usize], key: &str| {
        let pos = order.partition_point(|&i| rows[i].0.as_str() < key);
        order.get(pos).copied().filter(|&i| rows[i].0 == key)
    };
    let (ia, ib) = (index(&fa), index(&fb));
    let mut out = Vec::new();
    for (k, v) in &fa {
        let w = first(&fb, &ib, k).map(|i| fb[i].1.clone());
        if w.as_deref() != Some(v.as_str()) {
            out.push((k.clone(), Some(v.clone()), w));
        }
    }
    for (k, v) in &fb {
        if first(&fa, &ia, k).is_none() {
            out.push((k.clone(), None, Some(v.clone())));
        }
    }
    out
}

#[test]
fn nested_values_remain_comparable_at_the_depth_limit() {
    let nested = |n| {
        format!(
            "settings={}{}{}",
            "Item { value: ".repeat(35),
            n,
            " }".repeat(35)
        )
    };
    let diff = differ(&nested(1), &nested(2));
    assert_eq!(diff.len(), 1);
    assert_eq!(diff[0].0.matches(".value").count(), 32);
    assert!(diff[0].1.as_deref().unwrap().contains("value: 1"));
    assert!(diff[0].2.as_deref().unwrap().contains("value: 2"));
}

#[test]
fn indexed_diff_keeps_first_match_and_source_order() {
    assert_eq!(
        differ("z=1\na=2", "a=2\na=3\nb=4\nc=5"),
        vec![
            ("z".into(), Some("1".into()), None),
            ("b".into(), None, Some("4".into())),
            ("c".into(), None, Some("5".into())),
        ]
    );
}
