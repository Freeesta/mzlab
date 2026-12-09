//! `table compare --json` and the usage errors that come from the engine (`err.compare.quantity`, a selection that leaves nothing to treat).

use super::{run, table, SEL};

fn args<'a>(t: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    [&["table", "compare", t][..], more, &SEL].concat()
}

#[test]
fn json_is_the_default_form_and_csv_cannot_be_combined_with_it() {
    let (_, t) = table("json_flag");
    let plain = run(&args(&t, &[]));
    assert_eq!(plain.0, 0, "{}", plain.2);
    // --json and --format json are the default, byte for byte, for a run and for a plan
    assert_eq!(run(&args(&t, &["--json"])), plain);
    assert_eq!(run(&args(&t, &["--json", "--format", "json"])), plain);
    let dry = run(&args(&t, &["--dry-run"]));
    assert_eq!(run(&args(&t, &["--dry-run", "--json"])), dry);
    // CSV is another form of the same answer: asking for both is a usage error, never a silent choice
    let (code, out, _) = run(&args(&t, &["--json", "--format", "csv"]));
    assert_eq!(code, 2);
    assert!(
        out.contains(r#""error_key":"err.cli.usage""#) && out.contains("exclude each other"),
        "{out}"
    );
    // a failure with --json is the one error/1 on stdout, with its own code
    let (code, out, _) = run(&[
        "table", "compare", &t, "--json", "--ref", "nothing*", "--blank", "MQ*",
    ]);
    assert_eq!(code, 5);
    assert!(
        out.starts_with(r#"{"schema":"error/1""#) && out.contains("err.compare.selector"),
        "{out}"
    );
}

#[test]
fn a_height_of_a_csv_and_a_selection_with_nothing_to_treat_are_usage_errors() {
    let (_, t) = table("engine_usage");
    let (code, _, err) = run(&[
        "table",
        "compare",
        &t,
        "--ref",
        "s_t0",
        "--blank",
        "MQ*",
        "--quantity",
        "height",
    ]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("err.compare.quantity"), "{err}");
    // every column is a reference or a blank: no treated column is left
    let (code, _, err) = run(&["table", "compare", &t, "--ref", "s_t*", "--blank", "MQ*"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("err.stat.ref.notreated"), "{err}");
}

/// A selector that matches nothing (`kind=qc` is a glob, not a role word) answers with the selector grammar and every role word in `hint`.
#[test]
fn a_selector_miss_carries_the_grammar_and_the_role_words_in_the_hint() {
    let (_, t) = table("sel_hint");
    let (code, out, _) = run(&[
        "table", "compare", &t, "--json", "--ref", "kind=qc", "--blank", "MQ*",
    ]);
    assert_eq!(code, 5);
    let v = mzlab_core::json::parse(out.as_bytes()).unwrap();
    let hint = v
        .get("hint")
        .and_then(mzlab_core::json::Value::str)
        .unwrap();
    for w in [
        "role:WORD",
        "time:MINUTES",
        "--samples",
        "kind: and type: mean role:",
        "--dry-run",
    ] {
        assert!(hint.contains(w), "{w}: {hint}");
    }
    for w in mzlab_core::samples::TYPES {
        assert!(hint.contains(w), "{w}: {hint}");
    }
}

/// Without `--ref` the time-0 columns are the reference and without `--blank` the blank rule is skipped (invented table; the blank column is then treated).
#[test]
fn time_zero_is_the_default_reference_and_the_blank_is_optional() {
    let (_, t) = table("t0_default");
    let (code, out, err) = run(&["table", "compare", &t, "--pseudocount", "1000"]);
    assert_eq!(code, 0, "{err}");
    let v = mzlab_core::json::parse(out.as_bytes()).unwrap();
    let cols = |role: &str| {
        let c = v
            .get("roles")
            .and_then(|r| r.get(role))
            .and_then(|r| r.get("columns"));
        c.map(|c| c.arr().iter().filter_map(|x| x.str()).collect::<Vec<_>>())
    };
    assert_eq!(cols("reference").unwrap(), ["s_t0"]);
    assert_eq!(cols("blank").unwrap(), Vec::<&str>::new());
    assert!(cols("treated").unwrap().contains(&"MQ_blank"));
    let key = |k: &str| {
        let mut c = v.get("choices").unwrap().arr().iter();
        c.any(|x| x.get("key").and_then(|k| k.str()) == Some(k))
    };
    assert!(key("reference") && key("blank"));
    for r in v.get("rows").unwrap().arr() {
        for k in ["blank_level", "ratio_blank", "log2fc_blank", "blank_rho"] {
            assert!(r.get(k).is_some_and(|x| x.is_null()), "{k}");
        }
        assert_ne!(r.get("class").and_then(|c| c.str()), Some("blank_artefact"));
    }
    assert_eq!(
        run(&["table", "compare", &t, "--dry-run"]).0,
        0,
        "the plan shows the chosen roles"
    );
}
