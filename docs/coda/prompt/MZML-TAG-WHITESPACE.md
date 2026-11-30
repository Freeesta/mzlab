Read docs/coda/BRIEF.md.

# MZML-TAG-WHITESPACE: An mzML with a newline after `<spectrum` is indexed

**Goal.** The scan-table walk finds a `<spectrum` or `<chromatogram` tag whatever XML whitespace follows the name, and a stale `indexListOffset` cannot make it read the whole file.

**Why.** A valid mzML from a writer that breaks lines inside tags is refused as "index could not be built".

**Read first.** `docs/agenti/readers-open.md`; `crates/mzlab-core/src/scantable.rs` (`read_listed`, `read_walked`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-core/src/scantable.rs:576` and `:448`: the literal `<spectrum ` (with a space) is searched.
- Reproduced (release CLI, hand-written mzML of six spectra with a newline after `<spectrum`): `mzlab-cli file index F --cache DIR` exits 4, `err.file.index`, detail "more spectra than scans".
- `scantable.rs:416` (read, not run): the index blob is read from `indexListOffset` to the end of the file with no cap.

**Done means.** 1. Space, tab, CR and LF are accepted after the tag name in every literal tag search of the walk (grep them: `<spectrum `, `<chromatogram `, and list each in the PR body as fixed or fine); `<spectrumList` is still not taken for a spectrum. 2. Tests that fail today: the newline twin and a tab twin give the same scan table and the same peaks as the file with spaces. 3. The index-list read is capped (a size that a real list cannot pass; beyond it the walk is used) with a test on a file whose offset points at its first bytes. 4. Parity: the walk is shared by the engine `.wasm`, the app and the CLI; add the newline twin to a wasm = CLI index test, failing not skipping in CI. 5. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`motore`: 2,400,225 of 2,450,000 B.)

**Out of scope.** Chromatogram array terms (MZML-CHROM-TERMS); the panic at `spechead.rs:346` (READER-CRAFTED-INPUT).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
