//! The `quant` commands of their own file: `quant carryover` (the carry-over in the blanks of a sequence); `quant targets` and `quant union` sit in
//! `features.rs`, beside the feature commands they read.

#[path = "../quant_carryover_cmd.rs"]
pub(crate) mod quant_carryover_cmd;

use super::Entry;

pub(crate) static TABLE: &[Entry] = &[Entry::new(
    "quant carryover",
    "mzlab-cli quant carryover AREAS.csv --samples FILE [--set NAME=VALUE] [--json] [--dry-run] [--out PATH]   blank carry-over",
    quant_carryover_cmd::run,
)
.schema("carryover/1")
.exits(&[0, 2, 3, 4, 6])];
