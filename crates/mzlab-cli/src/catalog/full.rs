//! The flags of the detail form `commands --json PATH`: the flags of the table's usage line, then every other flag that the usage block of the
//! command's own `--help` names, so that the catalog and the help cannot drift. The compact listing keeps the table line alone (its byte cap).
//! A flag is required when every usage form of the command writes it outside `[ ]` and `( )`.

use super::{read, tokens, Flag, Usage};
use crate::cmd::Entry;

/// The usage forms of `e` in its own `--help`: each `mzlab-cli NAME ...` line of the usage block (with its continuation lines) whose words
/// start with the command's path, without the description after three spaces. Empty when the command prints only its table line.
pub(crate) fn help_forms(e: &Entry) -> Vec<String> {
    let Some(text) = crate::cmd::own_help(e) else {
        return Vec::new();
    };
    let (mut forms, mut inside, mut mine) = (Vec::<String>::new(), false, false);
    for line in text.lines() {
        let mut t = line.trim();
        if let Some(rest) = t.strip_prefix("usage:") {
            inside = true;
            t = rest.trim();
        }
        if !inside {
            continue;
        }
        if t.is_empty() {
            break;
        }
        let t = t.split("   ").next().unwrap_or(t);
        if let Some(rest) = t.strip_prefix("mzlab-cli ") {
            mine = rest == e.name || rest.starts_with(&format!("{} ", e.name));
            if mine {
                forms.push(rest.to_string());
            }
            continue;
        }
        // a continuation line of flags, or a `common: [...]` line that the forms name; a line of words is a description
        let flags = t
            .split_once(": ")
            .map_or(t, |(label, r)| if label.contains(' ') { t } else { r });
        match forms.last_mut() {
            Some(last) if mine && flags.starts_with(['[', '(', '-']) => {
                last.push(' ');
                last.push_str(flags);
            }
            _ => {}
        }
    }
    forms
}

/// The table line of `e` then its own usage forms: where every flag of the detail form is written.
#[cfg(test)]
pub(crate) fn usage_text(e: &Entry) -> String {
    let table = e.help.split("   ").next().unwrap_or(e.help);
    std::iter::once(table.to_string())
        .chain(help_forms(e))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The usage forms of `e` read like the table line (flags only matter here).
pub(crate) fn form_usages(e: &Entry) -> Vec<Usage> {
    let words = e.name.split(' ').count();
    help_forms(e)
        .iter()
        .map(|f| {
            let mut u = Usage::default();
            read(tokens(f).get(words..).unwrap_or(&[]), false, &mut u);
            u
        })
        .collect()
}

/// The description of `name` on its option line of the help text (`  --workers N   threads for ...`) and the deeper lines that go on with it.
fn described(text: &str, name: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let (i, first) = lines.iter().enumerate().find_map(|(i, l)| {
        let rest = l.trim_start().strip_prefix(name)?;
        if !(rest.is_empty() || rest.starts_with([' ', ','])) {
            return None;
        }
        let (_, d) = rest.split_once("  ")?;
        Some((i, d.trim()))
    })?;
    let mut d = first.to_string();
    for l in lines[i + 1..]
        .iter()
        .take_while(|l| indent(l) > indent(lines[i]) + 2 && !l.trim_start().starts_with('-'))
    {
        d.push(' ');
        d.push_str(l.trim());
    }
    (!d.is_empty()).then_some(d)
}

/// The flags of `table` (the usage of the table line) followed by those that only the command's own help names.
pub(crate) fn flags(e: &Entry, table: &Usage) -> Vec<Flag> {
    let forms = form_usages(e);
    let mut out = table.flags.clone();
    let text = crate::cmd::own_help(e).unwrap_or_default();
    for f in forms.iter().flat_map(|u| &u.flags) {
        if f.name == "--help" || out.iter().any(|x| x.name == f.name) {
            continue;
        }
        let mut f = f.clone();
        f.required = forms
            .iter()
            .all(|u| u.flags.iter().any(|x| x.name == f.name && x.required));
        f.help = described(&text, &f.name);
        out.push(f);
    }
    out
}
