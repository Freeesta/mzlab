//! `commands --find` for the reader of typed text (`ion read`): the words of the task reach it.

use super::{search, words};

#[test]
fn the_reader_of_a_typed_text_is_found_from_the_task() {
    for q in [
        "what is this typed text a number an m/z or a formula",
        "read every meaning of a typed expression formula adduct smiles",
        "interpret a retention time or a range written by hand",
    ] {
        let got: Vec<String> = search(&words(q))
            .into_iter()
            .take(3)
            .map(|(it, _, _)| it.name)
            .collect();
        assert!(
            got.iter().any(|g| g == "ion read"),
            "{q:?}: ion read not in {got:?}"
        );
    }
}
