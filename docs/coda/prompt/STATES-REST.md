Read docs/coda/BRIEF.md.

# STATES-REST: the other area-reading steps take `states`, and `below_loq` has a source

**Goal.** `table.pca` and `table.compare` (the steps that read the areas of a feature table as `table.stats` does) take the same `states` parameter and record it in `prov/1`; `below_loq` becomes a state that a step can really receive, or is stated as not accepted by these two steps.

**Why.** After STATES-PROV, `table.stats` and `quant.curve` accept `detected, forced, filled, below_loq, absent, na`, but nothing feeds them `below_loq`: `cell_state` never returns it for a table cell and `flag_state` never returns it for a response flag, so choosing it changes nothing. A PCA that mixes forced and detected areas cannot say so in its record.

**Read first.** `docs/agenti/value-states.md` ('States a statistic accepted'), `crates/mzlab-core/src/flow/states.rs`, `crates/mzlab-feat/src/flow_stat.rs` (`accepted_states`, `stats_text`), `crates/mzlab-feat/src/value_state.rs` (`under_loq`). Start with `grep -n 'value states' docs/agenti/INDICE.md`.

**Done means.** 1. `table.pca` and `table.compare` take `states` (no stored default, the current behaviour is the default) and write the additive `states` member in their `prov/1` entry; bytes unchanged elsewhere. 2. Decide with evidence where `below_loq` comes from for a table cell (the lowest calibrator of the plan) or document that these steps do not receive it, and reject the word with a keyed error if so. 3. Tests, a docs line, parity site=app=CLI. The wasm growth of `rotte` stays small: reuse `states::accepted`, no second parser.

**Out of scope.** Aligned CSV changes (row NA-CELL-STATE); mzTab-M per-cell state (row MZTAB-CELL-STATE).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
