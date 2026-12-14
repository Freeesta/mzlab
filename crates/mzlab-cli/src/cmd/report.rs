//! `report [--note TEXT] [--json]`: the anonymous error report of the error box («Send report», PR 4550) for an agent to paste or send itself; this
//! command sends nothing. Same headings, lines and title as `mzlab/web/bug-report-testo.js` (`campiDiagnostica` with the keys of `TIPI.crash`,
//! `rapporto`, `titolo`), byte for byte for the same values (`tests/test_report_cli.py` runs both). The CLI keeps no error history: «Recent errors: none».

use crate::Outcome;

const NONE: &str = "No description.";
const EMPTY: &str = "error report";
const PREFIX: &str = "[Bug] ";

/// The values the report shows: version (commit), system, mode, engine.
fn fields() -> [(&'static str, String); 4] {
    let commit = crate::citation::commit_short().unwrap_or("?");
    [
        ("mzLab", format!("{} ({commit})", crate::citation::VERSION)),
        (
            "Browser and system",
            format!(
                "mzlab-cli {} {}",
                std::env::consts::OS,
                std::env::consts::ARCH
            ),
        ),
        ("Mode", "cli".to_string()),
        ("Engine", "native".to_string()),
    ]
}

/// The Markdown body: the note (or «No description.») and the diagnostics.
pub(crate) fn body(note: &str) -> String {
    let what = match note.trim() {
        "" => NONE,
        w => w,
    };
    let mut l = format!("## What happened\n\n{what}\n\n## Diagnostics\n\n");
    for (label, v) in fields() {
        l.push_str(&format!("- {label}: {v}\n"));
    }
    l.push_str("- Recent errors: none");
    l
}

/// The issue title: prefix + first line of the note, spaces folded, cut after 70 UTF-16 units at the last word.
pub(crate) fn title(note: &str) -> String {
    let first = note.trim().lines().next().unwrap_or("");
    // like `replace(/\s+/g, " ")`: runs become one space, the ends are kept
    let mut line = String::new();
    for c in first.chars() {
        if !c.is_whitespace() {
            line.push(c);
        } else if !line.ends_with(' ') {
            line.push(' ');
        }
    }
    let units: usize = line.chars().map(char::len_utf16).sum();
    let s = if units > 70 {
        let (mut n, mut cut) = (0, String::new());
        for c in line.chars() {
            n += c.len_utf16();
            if n > 70 {
                break;
            }
            cut.push(c);
        }
        if let Some(i) = cut.rfind(char::is_whitespace) {
            cut.truncate(i);
        }
        cut + "…"
    } else {
        line
    };
    format!("{PREFIX}{}", if s.is_empty() { EMPTY } else { &s })
}

pub(crate) fn run(args: Vec<String>) -> Outcome {
    let (mut json, mut note, mut it) = (false, String::new(), args.into_iter());
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => json = true,
            "--note" => match it.next() {
                Some(n) => note = n,
                None => return Outcome::fail("--note needs a text"),
            },
            _ => return Outcome::fail(&format!("unknown argument {a}")),
        }
    }
    let body = body(&note);
    if !json {
        return Outcome::ok(format!("{body}\n").into_bytes());
    }
    let mut o = mzlab_core::json::Out::default();
    o.raw("{\"schema\":\"report/1\",\"kind\":\"crash\",\"title\":")
        .str(&title(&note));
    o.raw(",\"body\":").str(&body);
    o.raw(",\"sent\":false}\n");
    Outcome::ok(o.0.into_bytes())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_report_names_no_file_and_sends_nothing() {
        let v: serde_json::Value = serde_json::from_slice(
            &super::run(vec![
                "--json".into(),
                "--note".into(),
                "  It froze\nafter that".into(),
            ])
            .stdout,
        )
        .unwrap();
        assert_eq!(v["schema"], "report/1");
        assert_eq!(v["sent"], false);
        assert_eq!(v["title"], "[Bug] It froze");
        let b = v["body"].as_str().unwrap();
        assert!(b.starts_with(
            "## What happened\n\nIt froze\nafter that\n\n## Diagnostics\n\n- mzLab: "
        ));
        assert!(b.ends_with("- Mode: cli\n- Engine: native\n- Recent errors: none"));
        assert_eq!(super::title(""), "[Bug] error report");
        assert_eq!(
            super::title(&"word ".repeat(20)),
            format!("[Bug] {}…", "word ".repeat(14).trim_end())
        );
        assert_eq!(super::run(vec!["--note".into()]).code, 2);
    }
}
