Read docs/coda/BRIEF.md.

# SLOTS-PILLARS: the link-to-parent line of the feature view

**Goal.** The Slots tab of an open row (`TP_Mine/js/48_tp_slots.js`, `feature-slots/1` of `table slots`) ends with the line of screen D of `docs/studies/MZFLOW_SCREENS.md`: `Link to parent: [MS2 ...] [RT shift ...] [kinetics ...]`, read from the `pillars/1` of `tp.pillars` for that row (sign, reason, numbers), with the step that fills it when no `pillars/1` exists.

**Why.** LINK-PILLARS gave the step, its `pillars/1` text and a Flow result view (one line per row); the per-feature view does not show the pillars yet, because `feature-slots/1` reads the table and its blocks, not a Flow report.

**Read first.** `docs/agenti/interp.md` (`tp.pillars`), `crates/mzlab-cli/src/table_slots_cmd.rs`, `crates/mzlab-feat-slots-wasm/src/lib.rs`, `flow/lazy/flow-views-pillars.js`.

**Done means.** 1. `table slots` takes an optional `--pillars FILE` (`pillars/1`) and writes a `link` slot (filled, empty with its fill step `tp.pillars`); the same in the `.wasm` and the app, byte test. 2. The Slots tab shows the three marks with words and numbers, never colour alone.

**Out of scope.** A combined score; changing `pillars/1`.

**Follow-ups.** Closing step of the brief.
