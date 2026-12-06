Read docs/coda/BRIEF.md.

# ECOSAR-SITE: the page side of the ECOSAR exchange

**Goal.** On the site and in the app the user downloads the ECOSAR input list from a feature table (one button) and picks the ECOSAR result file to add the `_pred` columns to that table, with the rows left out and the unmatched IDs shown.

**Why.** The engine side exists: molkit `.wasm` `ecosar`, app kind `ecosar` of `feat/grafo`, `mzlab-cli mol ecosar`. Only the CLI reaches it from a person's hands today.

**Read first.** `docs/agenti/ecosar.md`, `docs/agenti/biotransformer.md` and `flow/lazy/flow-biot.js` (from BIOTRANSFORMER-SITE) for the same pattern, the table view area (`grep -n 'table' docs/agenti/INDICE.md`), `docs/agenti/languages.md` for the `lang/` keys.

**Already on main (re-check before coding).** The three engine halves and their parity test `tests/test_ecosar_wasm.py`.

**Done means.** 1. A button on the table view downloads `ID,SMILES` (the bytes of `mol ecosar`), through the engine and not JS. 2. A second button reads the result file and shows the added columns marked as predictions, with `skipped` and `unmatched`. 3. Text through `lang/en` keys. 4. One e2e test (synthetic `tests/dati/ecosar_*.csv`), run with `python3 tools/verifica.py --changed`. 5. Agent docs.

**Out of scope.** Running ECOSAR; feeding imported predictions to `annot.hazard`.

**Follow-ups.** Closing step of the brief.
