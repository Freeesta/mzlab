Read docs/coda/BRIEF.md.

# SEARCH-SCAN-FILE-JUMP: go to a scan number, a file or a sample by typing it

**Goal.** Skyline and FreeStyle let you go straight to a scan or a replicate. In mzLab the search box knows `rt 4.2` and `m/z`, not scans or files. Add:
- `scan 1234`, `#s1234`, `index 1233` -> that scan of the active file: chromatogram cursor at its RT, spectrum opened (MS2: the precursor shown); out of range -> "file has scans 1-980";
- a file or sample name fragment (`A_01`, `blank`) -> a group "Files": choose it as the active file, show/hide it, open its TIC; tolerant match (the fuzzy scoring of COMMANDS-FUZZY if merged);
- `scan 1234 in A_01` -> both;
- `next ms2`, `previous ms2` while a spectrum is open -> step through MS2 scans (also as commands with no shortcut).

**Where.** Mostly interface: the scan index (`rust-scans.js`) already knows numbers and RTs; reading of `scan N` and `in NAME` goes into the Rust reader (TEXT-READ-CORE) so the CLI reads it the same. CLI: `mzlab-cli spectrum get FILE --scan N --json` exists? Verify; if a scan cannot be addressed by number from the CLI, add it (`--scan`), with parity test. File-name matching stays in JS only if it is a pure filter of the open list (state why in the PR).

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/paletta.js`, `mzlab/web/rust-scans.js`, the `scan` toolbar menu (`barra.js`), `docs/agenti/cli-catalog.md`.

**Done means.** e2e with two synthetic files: `scan 10` opens scan 10 of the active file; `in` switches file; a missing number gives the calm range note; CLI addressing by scan number covered by a parity test.

**Out of scope.** Searching inside scan headers (filter strings) — a later row if wanted.

**Follow-ups.** Closing step of the brief. Estimated cost: small.
