//! The rule texts of `params_rules::TARGETS` are the "Rule" cells of the table in `docs/agenti/llm-params.md`: one source, no drift.

use mzlab_llm::params_rules::TARGETS;

const DOC: &str = include_str!("../../../docs/agenti/llm-params.md");

#[test]
fn every_rule_text_is_the_cell_of_its_row() {
    for (id, text, _) in TARGETS {
        let row = DOC
            .lines()
            .find(|l| l.starts_with(&format!("| {id} | ")))
            .unwrap_or_else(|| panic!("{id} has no row in docs/agenti/llm-params.md"));
        assert!(
            row.contains(&format!(" | {text} | ")),
            "{id}: the text in TARGETS and the Rule cell of its row differ"
        );
    }
}

#[test]
fn every_row_of_the_table_is_a_rule() {
    let rows = DOC.lines().filter(|l| l.starts_with("| R-")).count();
    assert_eq!(
        rows,
        TARGETS.len(),
        "rows of the table and rules of TARGETS"
    );
}

#[test]
fn blank_rule_text_matches_the_blank_filter() {
    let (_, text, _) = TARGETS.iter().find(|t| t.0 == "R-blank-1").unwrap();
    // the plain filter keeps a row whose largest sample area is at least ratio x the mean blank area, and `counts.blank` lists the rows it drops
    assert!(
        text.contains("largest sample area")
            && text.contains("mean blank area")
            && text.contains("counts.blank")
    );
}
