//! The `layout check` command: a saved panel layout (`layout/1`) checked on its own.

use super::Entry;

pub(crate) static TABLE: &[Entry] = &[Entry::new(
    "layout check",
    "mzlab-cli layout check FILE [--out PATH]   check a panel layout",
    crate::layout_cmd::run,
)
.schema("layout_check/1")
.exits(&[0, 1, 3, 4])];
