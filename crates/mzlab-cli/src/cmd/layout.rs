//! The `layout check` command: a saved panel layout (`layout/1`) checked on its own.

use super::Entry;

pub(crate) static TABLE: &[Entry] = &[Entry::new(
    "layout check",
    "mzlab-cli layout check FILE [--data FILE...] [--out PATH]",
    crate::layout_cmd::run,
),
    Entry::new(
        "layout render",
        "mzlab-cli layout render LAYOUT DATA... --out DIR [--dry-run]",
        crate::layout_render::run,
    )
    .schema("layout_render/1")
    .exits(&[0, 1, 2, 3, 4, 6]),
];
