Read docs/coda/BRIEF.md.

# BIOTRANSFORMER-SITE: the page side of the BioTransformer exchange

**Goal.** On the site and in the app the user writes the BioTransformer input file from the parent card (one button, a file download) and picks the output file as the `imported` input of `tp.generate` in the Flow tab, with the rows left out shown in the step result.

**Why.** The engine side exists: `hr` `.wasm` `tp_biot`, `tp_generate` with the imported texts, app kind `biot` of `feat/grafo`, `mzlab-cli mol biot`. Only the CLI reaches it from a person's hands today.

**Read first.** `docs/agenti/biotransformer.md`, `docs/agenti/flow-web.md` (TP steps, `F.webTp.generate`), the parent card area (`grep -n 'parent' docs/agenti/INDICE.md`), `docs/agenti/languages.md` for the `lang/` keys.

**Already on main (re-check before coding).** `flow/lazy/flow-web-tp.js` already maps the `imported` input of the plan to the OPFS file texts.

**Done means.** 1. A button on the parent card downloads `ID,SMILES` (the bytes of `mol biot`), through the engine and not JS. 2. The Flow tab offers the optional `imported` input for `tp.generate` and shows `imported.skipped` of the registry. 3. Text through `lang/en` keys. 4. One e2e test (synthetic output file `tests/dati/biotransformer_output.csv`), run with `python3 tools/verifica.py --changed`. 5. Agent docs.

**Out of scope.** Running BioTransformer; the proofs on imported entries (done: `docs/agenti/biotransformer.md` step 5).

**Follow-ups.** Closing step of the brief.
