Read docs/coda/BRIEF.md.

# PARENT-MS2-SCAN: The reference MS2 of the parent card: check the scan exists in the file and show it

**Goal.** Check that the scan named on the parent card exists in the reference MS2 file and show the spectrum.

**Why.** Follow-up of the parent card (`parent/1`). The card keeps the file name, its SHA-256 and a scan number but never opens the file, so a wrong scan is not noticed.

**Read first.** `docs/agenti/parent-card.md`, `flow/lazy/flow-parent-card.js`, the reader docs (`grep -n 'mzML' docs/agenti/INDICE.md`).

**Done means.** The scan is read with the existing readers (site `.wasm` + OPFS, app, CLI, byte-for-byte parity); a missing scan is an error with its key, not a silent card; the peaks are shown; files over 256 MB are hashed in chunks instead of refused. The function in the site (`.wasm` + OPFS), the app and the CLI with a byte-for-byte parity test (the wasm leg fails, not skips, in CI), `--json` with stable keys, a test that the entry point is found (`commands --find`). No existing output byte changes. Synthetic data only.

**Out of scope.** Matching the reference MS2 to a feature table (that is a separate step).

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
