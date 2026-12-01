Read docs/coda/BRIEF.md.

# PARENT-MOLFILE-FILE: A `.mol`/`.sdf` file picker on the Flow parent card (the card reads a molfile only from the CLI today)

**Goal.** Let the Flow parent card take a `.mol` or `.sdf` file from disk, with no upload.

**Why.** Follow-up of the parent card (`parent/1`). The CLI `mol parent` reads a molfile path; the site card is filled from a name, SMILES, the Draw canvas or a stored parent only.

**Read first.** `docs/agenti/parent-card.md`, `flow/lazy/flow-parent-card.js`, `docs/agenti/mol-draw.md` (the `open` route), `docs/agenti/flow-web.md`.

**Done means.** A file control on the card that sends the file through the existing `open` route, then builds the card; a browser test with a synthetic molfile; the stored parent stays `parent/1`. The function in the site (`.wasm` + OPFS), the app and the CLI with a byte-for-byte parity test (the wasm leg fails, not skips, in CI), `--json` with stable keys, a test that the entry point is found (`commands --find`). No existing output byte changes. Synthetic data only.

**Out of scope.** Several structures in one file (take the first one and say so on the card).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
