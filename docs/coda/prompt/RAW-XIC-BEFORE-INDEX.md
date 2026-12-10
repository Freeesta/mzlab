Read docs/coda/BRIEF.md.

# RAW-XIC-BEFORE-INDEX: an XIC while the index is still building

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). The vendor's programs answer a mass chromatogram by reading every scan at each request. mzLab answers it from its index in under a millisecond, but only once the index exists. While the index of a vendor file is building, answer an XIC straight from the file: decode the scans of the wanted level, sum the points inside the window per scan, on every core (one reader per thread over ranges of scans on native; in the browser one worker, in chunks), and give partial results so the trace fills from left to right. «Decode every scan» of a 32 MB Orbitrap file takes 0.024 s on one thread (study, section 2), so even a 1.6 GB file is about a second on one core.

**Read first.** `crates/mzlab-core/src/rawxic.rs` and `docs/agenti/raw-access.md` (the `raw xic` route and its ion statistics: reuse, do not write a second integrator), `crates/mzlab-core/src/idxsearch.rs` (how the index sums a window: the numbers must be the same), `crates/mzlab-core/src/mzidx_reader.rs` (`spettro`, `cut`), `crates/mzlab-desktop/src/idxbuild.rs` (`pool_size`), `crates/mzlab-rawxic-wasm/`.

**Choices already made.** The window rule is the index's own (same edges, same tolerance in ppm or Da, same handling of profile points). The request is cancelled when the index becomes ready and the view asks the index instead; the two answers must then be equal, so nothing moves. No new `.wasm` module: the existing readers or `rawxic` module, inside the growth rule of `docs/agenti/wasm-caps.md`.

**Done means.**
- For any window and level, the complete trace from the file equals bit for bit the trace of the index route, on the made-up reader (`crates/mzlab-core/tests/fake_reader`: equal m/z in several scans, out-of-range m/z, empty scans, both polarities) and on the `.raw` corpus when present; a partial answer is a prefix of the complete one.
- App, site and CLI parity; the CLI route is `raw xic` without `--cache` on a vendor file (state what it shares).
- Measured in the PR body: time to the complete XIC with 1 thread and with all cores on a synthetic file of at least 500 MB, against the time to build the index.
- e2e with a slowed index: the XIC appears and fills before the index is done.
- `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
