Read docs/coda/BRIEF.md.

# MS2-LINK-SLOT: The MS2 slot of a feature reads the linked MS2

**Goal.** `feature-slots/1` (`table slots`, `crates/mzlab-feat/src/slots.rs`) and `row/2` (`table row`) fill the MS2 slot from an `ms2links/1` given beside the table (`--links FILE` and the same input on the page): CE, apex RT, scan count, file and SHA-256, N-rule parity, auto or user; an empty slot keeps naming `features.ms2_link` as the step that fills it.

**Why.** mzflow study row 9 and screen D (`docs/studies/MZFLOW_SCREENS.md` §D, "MS2 (net, per polarity)"): the feature view shows the MS2 that the step linked, with its provenance.

**Read first.** `crates/mzlab-feat/src/ms2links/`, `docs/schemi/ms2links-1.json`, `crates/mzlab-feat/src/slots.rs`, `crates/mzlab-feat/src/row.rs`, `docs/agenti/mzfeat-table.md`.

**Already on main.** `features.ms2_link` writes `ms2links/1` on site and app; `slots.rs` names the step as the source of the MS2 slot but does not read its result.

**Done means.** 1. Slot and row read the links, site (`slots` .wasm) and app byte for byte, with a test. 2. CLI flag with `--json` stable keys and the catalog row. 3. Existing bytes unchanged without the new input.

**Out of scope.** The net spectrum itself (`spectrum get --peak auto` already gives it).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
