//! Each subcommand of a group that shares one help text prints its own help: its usage forms and paragraph, never a sibling's.

use crate::execute;

fn help(path: &str) -> String {
    let mut args: Vec<String> = path.split(' ').map(String::from).collect();
    args.push("--help".into());
    let o = execute(&args);
    assert_eq!(o.code, 0, "{path}: {}", o.stderr);
    String::from_utf8(o.stdout).unwrap()
}

/// The usage lines of a help text: those that name a `mzlab-cli` command (the title line `mzlab-cli PATH: ...` is not one).
fn forms(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            l.trim_start()
                .strip_prefix("usage:")
                .unwrap_or(l)
                .trim_start()
                .strip_prefix("mzlab-cli ")
        })
        .map(|r| r.split("   ").next().unwrap_or(r).to_string())
        .filter(|r| !r.split(' ').take(4).any(|w| w.ends_with(':')))
        .collect()
}

#[test]
fn every_sibling_has_its_own_help() {
    let groups: &[&[&str]] = &[
        &[
            "dad subtract",
            "dad spectrum",
            "dad trace",
            "dad ms-at",
            "dad delay",
            "dad peaks",
            "dad purity",
        ],
        &[
            "msn lib add",
            "msn lib build",
            "msn lib export",
            "msn lib search",
        ],
        &[
            "sample design propose",
            "sample design validate",
            "sample design canonical",
        ],
        &["llm tools", "llm replay"],
        &["file inventory", "file verify"],
    ];
    for g in groups {
        let texts: Vec<String> = g.iter().map(|p| help(p)).collect();
        for (p, t) in g.iter().zip(&texts) {
            let f = forms(t);
            assert!(
                !f.is_empty() && f.iter().all(|r| r.starts_with(&format!("{p} ")) || r == p),
                "{p}: {f:?}\n{t}"
            );
            assert!(t.contains(" --help"), "{p} points to its group:\n{t}");
        }
        for (i, a) in texts.iter().enumerate() {
            assert!(
                texts[i + 1..].iter().all(|b| b != a),
                "{}: same help as a sibling",
                g[i]
            );
        }
    }
}

#[test]
fn a_sibling_paragraph_and_flag_are_left_out() {
    let t = help("dad ms-at");
    assert!(t.starts_with("mzlab-cli dad ms-at: "), "{t}");
    assert!(
        t.contains("  ms-at ") && !t.contains("  subtract ") && !t.contains("  peaks "),
        "{t}"
    );
    // --format is named by the trace and peaks forms only; --sample by no form: it is kept
    assert!(
        !t.contains("  --format") && t.contains("  --sample ID"),
        "{t}"
    );
    let v = help("file verify");
    assert!(
        v.contains("  verify ") && !v.contains("  inventory ") && !v.contains("  --full"),
        "{v}"
    );
    let c = help("sample design canonical");
    assert!(
        c.contains("  --out PATH") && !c.contains("  --samples"),
        "{c}"
    );
}

#[test]
fn the_group_help_is_unchanged_when_no_form_matches() {
    let text = "mzlab-cli g: x.\n\nusage: mzlab-cli g a X\n\n  a  one\n";
    assert_eq!(super::of(text, "g b"), text);
    assert_eq!(super::of(text, "g"), text);
}
