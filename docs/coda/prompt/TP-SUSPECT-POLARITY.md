Read docs/coda/BRIEF.md.

# TP-SUSPECT-POLARITY: the polarity of a C suspect in the union table

**Goal.** The rows of `tp.suspects` carry the polarity of their hypotheses registry (`hypotheses/3`, `polarity`); today it is only written in the recipe of `<id>.mzfeat`, because `union::series_csv` has no polarity column. Make it reach `features.union` (and `quant.targets`) as a column, off unless the series differ, without changing the bytes of existing outputs.

**Why.** TP-SUSPECT-TABLE could not change `series_csv` (out of scope: bytes of existing outputs). A union of a negative-mode A table and a positive C table is not told apart yet.

**Read first.** `crates/mzlab-feat/src/flow_suspects.rs`, `crates/mzlab-feat/src/union.rs` (`series_csv`), `docs/agenti/recipes.md` ("TP study").

**Done means.** 1. The polarity column on site (`.wasm` + OPFS) and in app and CLI, one parity test (wasm leg fails in CI, not skips). 2. `workflow_tp_tests.rs` asserts it. 3. Catalogs and recipe, minimal text.

**Out of scope.** Two parents; the polarity pairing of two methods (`features.pair`).

**Follow-ups.** Closing step of the brief.
