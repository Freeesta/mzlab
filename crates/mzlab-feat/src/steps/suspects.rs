//! `tp.suspects`: the descriptor of the step that writes the hypotheses of `tp.generate` as a feature table (`flow_suspects`), one row per hypothesis, so the
//! suspects join `features.union` beside a measured table. The defaults are the ones of `flow_suspects::suspects_table`.

use mzlab_core::step::{DataType, Param, Port, Status, Step};

use super::tabui::{algorithm, tabui_step, INTERP_CEILING, INTERP_WASM};

pub(super) fn suspects() -> Step {
    Step {
        ins: vec![Port::new("hypotheses", DataType::Transform, "Hypotheses of the parent (tp.generate)")],
        outs: vec![Port::new("table", DataType::Table, "One row per hypothesis: m/z, RT window, adduct and source; no sample cells").format("suspects/1")],
        params: vec![
            Param::number("rt", "Parent RT").min(0.0).max(600.0).default_num(0.0).unit("min")
                .doc("RT of the parent; every hypothesis without an RT of its own is searched around it (0 = unknown: the whole run)")
                .tip("RT of the parent; 0 means unknown."),
            Param::number("rt_win", "RT half-window").min(0.0).max(600.0).default_num(1.0).unit("min")
                .doc("Half-width of the RT window around the parent RT, or around the RT a hypothesis carries"),
            Param::number("rt_end", "Run length").min(0.0).max(600.0).default_num(60.0).unit("min")
                .doc("Upper edge of the window of a hypothesis when no RT is known")
                .advanced(),
        ],
        algorithms: vec![algorithm(
            "hypothesis_rows",
            "One row per hypothesis",
            "Each hypothesis of the registry becomes a row (m/z, adduct, neutral mass, source bits) in the order of m/z, with the RT window of its own RT, the parent RT or the whole run.",
            Status::Available,
        )],
        default_algorithm: Some("hypothesis_rows"),
        errors: vec!["err.suspects.registry", "err.suspects.empty", "err.suspects.param"],
        ..tabui_step(
            "tp.suspects",
            "Suspects as a table",
            "Writes the hypotheses of tp.generate as a feature table, one row per hypothesis with its m/z, RT window, adduct and source, so the suspects can join features.union with the measured table.",
            INTERP_WASM,
            INTERP_CEILING,
        )
    }
}
