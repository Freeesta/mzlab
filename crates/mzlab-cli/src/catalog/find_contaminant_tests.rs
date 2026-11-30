//! `commands --find` for the contaminant flag of an inclusion list: the step that carries it is among the first three answers.

use super::{search, words};

#[test]
fn flagging_blank_contaminants_on_the_inclusion_list_finds_the_inclusion_step() {
    let got: Vec<String> = search(&words("flag blank contaminants on the inclusion list"))
        .into_iter()
        .take(3)
        .map(|(it, _, _)| it.name)
        .collect();
    assert!(got.iter().any(|g| g == "export.inclusion"), "{got:?}");
}
