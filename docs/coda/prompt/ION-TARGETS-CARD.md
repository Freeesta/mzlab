Read docs/coda/BRIEF.md.

# ION-TARGETS-CARD: the ion factor of each file on the site card of `quant.targets`

**Goal.** With `ions` on, the card of the Flow step `quant.targets` on the site shows the factor of each file and polarity (`ions_per_cps`, its source and scan type) and the text of `warn.quant.targets.noIonScale`, read from the log the step already writes.

**Why.** The factor is in the table and in the log (`files[].ion_scale`), but a user of the site sees only the CSV. The choice of the factor should be visible where the step runs, as the offset hints already are (`flow-web-quanttargets.js`).

**Read first.** `docs/agenti/quant-targets.md` (the ion scale lines and the hints), `flow/lazy/flow-web-quanttargets.js`, `tests/test_quant_targets_wasm.py`, `docs/agenti/flow-web.md` and `.claude/rules/frontend.md` for the card rules.

**Done means.** 1. The card lists one line per file and polarity from `files[].ion_scale` of the log, text through `lang/` keys. 2. A test with synthetic files of known factor (browser test and a Node check of the data the card reads). 3. Nothing changes without `ions`. 4. Catalogs and `related.rs` words only if a command changes. No `rotte` growth.

**Out of scope.** Reading more method labels than `ionfacts` knows (ION-COUNTS-LABELS); new factors; any change of the table or log bytes.

**Follow-ups.** Closing step of the brief.
