//! Where a file was acquired: the path it had on the instrument PC (`method/1.origin.source_path`) and the privacy rule of the mzML we write.
//! A converted mzML keeps the file name only; folders, computer and user names stay out unless the caller asks (`--keep-origin`).

use crate::json::{parse, write_value, Out, Value};

/// `userParam`s of the mzML run that hold a folder, a file path, a computer or a person (the Thermo converter writes them as `opentfraw.*`).
pub const IDENTITY_PARAMS: &[&str] = &[
    "opentfraw.original_file_path",
    "opentfraw.original_file_name",
    "opentfraw.instrument_method_file",
    "opentfraw.processing_method_file",
    "opentfraw.computer_name",
];

/// The part of a path after the last `\` or `/`.
pub fn base_name(p: &str) -> &str {
    p.rsplit(['\\', '/']).next().unwrap_or(p)
}

/// A Windows drive path (`D:\Lab\x.raw`) or a share (`\\pc\x`).
pub fn is_win_path(v: &str) -> bool {
    let b = v.as_bytes();
    (b.len() > 3 && b[0].is_ascii_alphabetic() && &b[1..3] == b":\\") || v.starts_with("\\\\")
}

/// The folder of a Thermo sequence row joined to its file name (`D:\Lab` + `a.raw`); the name alone when the folder is empty.
pub fn join_path(dir: &str, name: &str) -> Option<String> {
    let (dir, name) = (dir.trim(), name.trim());
    if name.is_empty() && dir.is_empty() {
        return None;
    }
    if dir.is_empty() || base_name(name) != name {
        return Some(if name.is_empty() { dir } else { name }.to_string());
    }
    let sep = if dir.contains('/') && !dir.contains('\\') {
        '/'
    } else {
        '\\'
    };
    Some(format!("{}{sep}{name}", dir.trim_end_matches(['\\', '/'])))
}

/// The first drive path in `text` that ends with `ext` (`.wiff`, case ignored): the path a UTF-16 string of a file holds.
pub fn path_ending(text: &str, ext: &str) -> Option<String> {
    let low = text.to_ascii_lowercase();
    let end = low.find(&ext.to_ascii_lowercase())? + ext.len();
    let head = &text[..end];
    (0..head.len())
        .filter(|&i| head.is_char_boundary(i))
        .map(|i| &head[i..])
        .find(|s| is_win_path(s) && !s[..s.len() - ext.len()].contains(['\0', '\n', '\r', '"']))
        .map(String::from)
}

/// `text` with every drive path or share cut to its file name (`D:\Lab\a.raw` gives `a.raw`).
pub fn redact_paths(text: &str) -> String {
    let stop =
        |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '|' | ',' | ';' | ')');
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let at = rest
            .char_indices()
            .find(|&(i, c)| {
                (c.is_ascii_alphabetic() || c == '\\')
                    && is_win_path(&rest[i..])
                    && !rest[..i].ends_with(|p: char| p.is_alphanumeric())
            })
            .map(|(i, _)| i);
        let Some(i) = at else { break };
        out += &rest[..i];
        let tail = &rest[i..];
        let end = tail.find(stop).unwrap_or(tail.len());
        out += base_name(tail[..end].trim_end_matches(['\\', '/']));
        rest = &tail[end..];
    }
    out + rest
}

fn redact_all(v: &mut Value) {
    match v {
        Value::Str(s) => *s = redact_paths(s),
        Value::Arr(a) => a.iter_mut().for_each(redact_all),
        Value::Obj(m) => m.iter_mut().for_each(|(_, x)| redact_all(x)),
        _ => {}
    }
}

fn drop_keys(v: &mut Value, keys: &[&str]) {
    if let Value::Obj(m) = v {
        m.retain(|(k, _)| !keys.contains(&k.as_str()));
    }
}

fn base_of(v: &mut Value, key: &str) {
    if let Value::Obj(m) = v
        && let Some((_, x)) = m.iter_mut().find(|(k, _)| k == key)
        && let Value::Str(s) = x
        && base_name(s) != s
    {
        *s = base_name(s).to_string();
    }
}

/// `method/1` with the privacy rule applied: `origin.source_path` and `sample.method_file` cut to the file name, the operator and computer
/// out, the `fields` flagged `identity` and the ones whose value is a drive path out. A text that is not a document comes back as it was.
pub fn scrub(doc: &str) -> String {
    let Ok(mut v) = parse(doc.as_bytes()) else {
        return doc.to_string();
    };
    if let Value::Obj(root) = &mut v {
        for (k, x) in root.iter_mut() {
            match k.as_str() {
                "origin" => base_of(x, "source_path"),
                "sample" => base_of(x, "method_file"),
                "fields" => {
                    if let Value::Arr(a) = x {
                        a.retain(|f| {
                            f.get("identity").and_then(Value::bool) != Some(true)
                                && !f.get("value").and_then(Value::str).is_some_and(is_win_path)
                        });
                    }
                }
                "raw" => redact_all(x),
                "operator" => drop_keys(x, &["user", "computer"]),
                _ => {}
            }
        }
        root.retain(|(k, x)| !(k == "operator" && x.entries().is_empty()));
    }
    let mut o = Out::default();
    write_value(&mut o, &v);
    o.0
}

#[cfg(test)]
#[path = "method_origin_tests.rs"]
mod tests;
