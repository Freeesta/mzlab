Read docs/coda/BRIEF.md.

# TP-SUSPECT-TABLE: C suspects as a feature table

**Goal.** One Flow step that turns the hypotheses of `tp.generate` (`hypotheses/3`) into a feature table (`mzfeat`, one row per hypothesis: m/z, RT window from the parent's RT if known, polarity, source rule), so `features.union` can take it beside the A table and write `origin` A, C or both.

**Why.** TP-TEMPLATE (`docs/recipes/tp-study.mzflow.json`) could only feed `features.union` the A table: `tp.filter` writes `filtri/1` and `tp.link` a `tp` type, neither a `table` port input. So the origin column says `gap.mzfeat` for every target. Study: `docs/studies/MZFLOW_STUDY.md` (rows 7 and 15).

**Read first.** `crates/mzlab-feat/src/steps/union.rs`, `steps/tabui.rs` (`tp.generate`), `docs/agenti/recipes.md` ("TP study"), `crates/mzlab-cli/src/workflow_tp_tests.rs`, `flow/lazy/flow-names.js` (`tpstudy`).

**Already on main (re-check before coding).** `features.union` with `origin=on`; the TP study template; `tp.generate` and `tp.link`.

**Done means.** 1. The step on site (`.wasm` + OPFS) and in app and CLI, one parity test (wasm leg fails in CI, not skips). 2. The TP study plan and its Flow template wire it into `uni.table`; `workflow_tp_tests.rs` asserts origin values A and C. 3. Listed in the agent catalogs and the recipe; catalog headroom is tiny, keep text minimal.

**Out of scope.** Two parents; changing the bytes of existing outputs.

**Follow-ups.** Closing step of the brief.
