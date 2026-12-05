//! `commands --find` for the nominal-resolution hint: the words of a user who loses low-mass products or sees one ion in two rows, and of one who asks whether
//! the nominal profile fits the data, reach `estimate` (which measures the signature and names the preset) among the first three answers; so do the words
//! of the presets named after the instrument.

use super::{search, words};

const TASKS: &[(&str, &str)] = &[
    ("does my data need the nominal preset", "estimate"),
    ("nominal resolution preset hint", "estimate"),
    ("which preset for nominal resolution data", "estimate"),
    (
        "low mass products lost nominal resolution",
        "features.detect",
    ),
    ("one ion in two rows nominal resolution", "features.detect"),
];

#[test]
fn the_words_of_the_nominal_question_reach_the_estimate_and_the_detect_preset_among_the_first_three(
) {
    for (task, want) in TASKS {
        let got: Vec<String> = search(&words(task))
            .into_iter()
            .take(3)
            .map(|(it, _, _)| it.name)
            .collect();
        assert!(
            got.iter().any(|g| g == want),
            "{task:?}: {want} not in {got:?}"
        );
    }
}

const BINNED: &[&str] = &[
    "nominal bins of a spectrum minus a blank",
    "subtract a blank from a spectrum cut into nominal bins",
    "residue at the wrong bin after subtracting a blank",
    "sum of the scans of a window in nominal bins",
];

#[test]
fn the_words_of_a_blank_subtracted_or_summed_binned_spectrum_reach_spectrum_get_among_the_first_three(
) {
    for task in BINNED {
        let got: Vec<String> = search(&words(task))
            .into_iter()
            .take(3)
            .map(|(it, _, _)| it.name)
            .collect();
        assert!(
            got.iter().any(|g| g == "spectrum get"),
            "{task:?}: spectrum get not in {got:?}"
        );
    }
}

/// The presets named after the instrument: a user who names the instrument or its tolerance reaches the detection or the alignment that carry them.
const INSTRUMENT: &[(&str, &str)] = &[
    ("preset named after the instrument", "features.detect"),
    ("orbitrap preset", "features.detect"),
    ("orbitrap 5 ppm tolerance preset", "features.align"),
    ("unit resolution 0.5 da tolerance preset", "features.align"),
];

#[test]
fn the_words_of_an_instrument_preset_reach_the_steps_that_carry_it_among_the_first_three() {
    for (task, want) in INSTRUMENT {
        let got: Vec<String> = search(&words(task))
            .into_iter()
            .take(3)
            .map(|(it, _, _)| it.name)
            .collect();
        assert!(
            got.iter().any(|g| g == want),
            "{task:?}: {want} not in {got:?}"
        );
    }
}
