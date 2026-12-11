Read docs/coda/BRIEF.md.

# SEQ-CARRYOVER: carry-over measured along the injection order

**Goal.** For each ion of a list (m/z or transition, RT window), report how much signal remains in the blank or wash injected right after a loaded sample: area in the previous sample, area in the blank, the ratio in percent, and the same for the next blanks until a sample comes. A measure only: nothing is removed or filtered.

**Why.** Carry-over is a sequence effect that no single-file view shows. `docs/studies/TP_SCREENING_RULES.md` lists the check as absent (`blank_kind` `wash` exists in `samples/1` and nothing reads it). Idea 3a of `docs/studies/CROSS_FIELD_IDEAS_2026_12.md`.

**Read first.** `docs/agenti/samples.md` (roles, `injection_order`, `blank_kind`), `docs/agenti/quant-targets.md` (one sweep per file, value states), `docs/agenti/value-states.md`, `crates/mzlab-core/src/samples/mod.rs`.

**Scope.**
- Rust: a function that takes the `samples/1` table and the per-file areas of the listed ions (the `quant.targets` sweep) and returns, per ion and per blank, the previous non-blank file, both areas with their states, the percent and the position after the sample (1, 2, 3...). Order = `injection_order`; say in the output where the order came from. A blank whose previous sample has no peak gets the state, not a number. Threshold for the flag is a `--set` parameter, its default printed, off by default.
- CLI: `quant carryover` with `--json` (new schema `carryover/1`), `--dry-run`, distinct exit codes, listed in the agent catalogs. Site and app: the same route, a table in the place where the target list results show (low and high resolution); text through `lang/` keys.
- Parity test site, app, CLI on a synthetic sequence: sample, blank, blank, sample, wash, with an invented decay.

**Done means.** The table is right on the synthetic sequence in the three places, byte for byte; an agent finds it with `commands --find carryover`; `python3 tools/pre_pr.py` green.

**Out of scope.** Removing carry-over rows from a feature table; turning the QA/QC panel on; a timeline view.

**Follow-ups.** Closing step of the brief.
