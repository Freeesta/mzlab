//! The step `export.inclusion`: the inclusion list of the expected products, with the contaminant columns when a table and its samples are wired.

use mzlab_core::step::{DataType, Param, Port, RunsIn, Step};

use super::tabui::{INTERP_CEILING, INTERP_WASM};

/// `export.inclusion`: the inclusion list of the products expected in the plan, to inject the samples again in targeted MS2 (`export_inclusione`).
pub(super) fn export_inclusion() -> Step {
    let params = vec![
        Param {
            list: Some("adducts"),
            ..Param::text("adducts", "Adducts")
        }
            .doc("Adducts of the ion table separated by commas, or a list of your own as a CSV with the header name;delta;charge;comment; one row per product and adduct; left empty it is [M-H]- for products linked in negative mode and [M+H]+ otherwise"),
        Param::number("rt_window", "RT half window")
            .min(0.0)
            .default_num(0.5)
            .unit("min")
            .doc("Each row spans the expected RT of the product plus and minus this; the start is never below 0"),
        Param::number("blank_fold", "Contaminant fold")
            .min(1.0)
            .default_num(3.0)
            .doc("With a table and its samples wired: an ion whose best sample area is under this many times its mean blank area is marked contaminant=yes; no row is removed")
            .tip("An ion whose best sample area is under this many times its mean blank area is marked contaminant."),
        Param::number("blank_tol", "Blank match tolerance")
            .default_num(0.0)
            .doc("m/z tolerance that matches an ion to a table row: ppm, negative = Da; 0 = 10 ppm, or 0.5 Da for a unit-resolution table")
            .tip("Matches an ion to a table row: ppm, negative means Da, 0 means 10 ppm (0.5 Da at unit resolution)."),
    ];
    let optional = |p: Port| Port {
        optional: true,
        ..p
    };
    Step {
        ins: vec![
            Port::new("tp", DataType::Tp, "Expected products with their RT (a JSON list, or the table of tp.link)"),
            optional(Port::new("table", DataType::Table, "Feature table with blank files: adds the contaminant columns")),
            optional(Port::new("samples", DataType::Samples, "Roles of the files of the table (needed with table)")),
        ],
        outs: vec![Port::new("report", DataType::Report, "Inclusion list as CSV").format("csv:inclusion")],
        params,
        runs_in: RunsIn {
            wasm: Some(INTERP_WASM),
            wasm_ceiling_bytes: Some(INTERP_CEILING),
            native: true,
        },
        errors: vec!["error.export.adduct", "error.badSamples", "error.newerFormat", "error.tpNoBlock", "error.rete.noInterp"],
        ..Step::core(
            "export.inclusion",
            "Export inclusion list",
            "Writes the m/z and RT windows of the expected products as a CSV in the columns of the inclusion list of mzFinder, sorted by RT; with a table and its samples wired it adds contaminant columns (blank fold of ions also seen in the blanks) and removes no row; it adds no level and no verdict.",
        )
    }
}
