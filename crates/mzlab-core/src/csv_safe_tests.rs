use super::*;

#[test]
fn formula_starts_get_a_quote_and_round_trip() {
    for s in ["=1+1", "+x", "@SUM(A1)", "-cmd", "\tx", "\rx"] {
        let w = text_cell(s);
        assert_eq!(w, format!("'{s}"));
        assert_eq!(strip_guard(&w), s);
    }
}

#[test]
fn ordinary_names_and_numbers_do_not_change() {
    for s in [
        "(-)-epicatechin",
        "2-chlorophenol",
        "-0.5x",
        "",
        "plain",
        "'quoted",
        "'",
    ] {
        if s == "-0.5x" {
            assert_eq!(text_cell(s), "'-0.5x"); // text, not a number: the number writer never calls this
            continue;
        }
        assert_eq!(text_cell(s), s);
        assert_eq!(strip_guard(s), s);
    }
}

#[test]
fn already_text_numbers_keep_their_sign() {
    for s in ["-0.5", "+3", "-1e-3", "5", "+", "-"] {
        assert_eq!(safe_cell(s), s);
    }
    for s in ["=1+1", "-cmd", "@SUM(A1)", "-1+1"] {
        assert_eq!(safe_cell(s), format!("'{s}"));
    }
}

#[test]
fn a_number_with_a_leading_tab_or_cr_is_still_guarded() {
    assert_eq!(safe_cell("\t3"), "'\t3");
    assert_eq!(safe_cell("\r-0.5"), "'\r-0.5");
}
