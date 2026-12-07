Read docs/coda/BRIEF.md.

# BIOTRANSFORMER-FORMAT: check the reader against a real output

**Goal.** Confirm or correct the column names and the input layout that `crates/mzlab-feat/src/hypo/biot.rs` assumes for BioTransformer files.

**Why.** The reader and the `ID,SMILES` input were written from the tool's documented CSV, without a real run (stated in the PR of BIOTRANSFORMER-IO). Header aliases are the only link to the tool.

**Read first.** `docs/agenti/biotransformer.md`, `crates/mzlab-feat/tests/biot.rs`, `docs/studies/TRANSFORMATION_RECORD.md` (licence rule: read what the user produces, take no rule file or code).

**Needs.** Ask the coordinator for format facts only: the header line of one real output CSV and the delimiter, never a row of data or a compound name. This row is held until the owner answers.

**Done means.** 1. The aliases of `read_csv` cover the real header; a synthetic file with that header (made by hand, no real compound) is added to `crates/mzlab-feat/tests/biot.rs` and `tests/dati/`. 2. The input layout is confirmed or fixed in `export_input`; the parity fixture `tests/dati/biotransformer.json` is regenerated with the CLI. 3. `docs/agenti/biotransformer.md` drops its unverified-format note.

**Out of scope.** Running BioTransformer.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
