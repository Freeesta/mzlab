//! Spreadsheet-formula guard for the text cells of CSV/TSV exports. A cell that starts with `= + - @`, a tab or a carriage return runs as a
//! formula in Excel or LibreOffice (CSV injection), and names come from files and libraries a stranger can share. The writer puts one `'`
//! before such a cell; the reader of mzLab's own CSV takes it off again, so a round trip keeps the name. Numbers never pass through here.
use std::borrow::Cow;

const TRIGGERS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];

/// The text cell with a leading `'` when a spreadsheet would read it as a formula; any other text comes back unchanged.
pub fn text_cell(s: &str) -> Cow<'_, str> {
    if s.starts_with(TRIGGERS) {
        Cow::Owned(format!("'{s}"))
    } else {
        Cow::Borrowed(s)
    }
}

/// Like `text_cell` for a cell that was already turned into text: a plain number (`-0.5`, `+3`) or a lone sign (`+`, `-`, a polarity) stays as it is, any other text is guarded.
pub fn safe_cell(s: &str) -> Cow<'_, str> {
    if s.starts_with(TRIGGERS) && (matches!(s, "+" | "-") || s.trim().parse::<f64>().is_ok()) {
        Cow::Borrowed(s)
    } else {
        text_cell(s)
    }
}

/// Undoes `text_cell`: takes off the `'` only when it stands before a trigger character (a name that really starts with `'` stays).
pub fn strip_guard(s: &str) -> &str {
    match s.strip_prefix('\'') {
        Some(rest) if rest.starts_with(TRIGGERS) => rest,
        _ => s,
    }
}

#[cfg(test)]
#[path = "csv_safe_tests.rs"]
mod tests;
