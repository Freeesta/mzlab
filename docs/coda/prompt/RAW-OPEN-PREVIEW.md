Read docs/coda/BRIEF.md.

# RAW-OPEN-PREVIEW: the first TIC of a vendor file, measured and pinned

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). The file's own scan index gives the TIC at once, and mzLab already uses it: the site reads it while the files are copied (`native_early_tic`, `crates/mzlab-wasm/src/natives_engine.rs`), the app sends it in its index progress (PR 4502, `crates/mzlab-desktop/src/idx_progress.rs`, `idxbuild_nat.rs`) and the chromatogram panel opens on it (PR 4516, `mzlab/web/tic-provvisorio.js`). Verify on `origin/main` that both are merged; if one is not, stop and say so. What is left is to make that first TIC as early as it can be and to keep it so:
1. Opening the reader reads about 1 KB per scan at the end of the file (measured: 7.6 MB of a 31.8 MB file of 6916 scans, in 1051 reads, 0.027 s): the scan index is under 0.1 KB of that, the rest is scan events and trailers. Split the opening so the early TIC needs the scan index alone (and the levels, to keep the MS1 scans: `readers::tic_ms1`), and the rest is read when the build asks for it. Same reader afterwards, same index bytes.
2. In the app the early TIC is taken inside the index build, after the dataset is opened and checked and while a second thread starts hashing the file from its first byte (`upload::with_parallel_prints`): on a cold external disk the two compete. Take the early TIC first, then start the rest.
3. A CLI answer for agents with the same numbers: the nearest existing command (`raw info`, `docs/agenti/raw-access.md`) gains the declared TIC of the scan index without building an index (`--json`, stable keys, schema, catalog entry), so the three legs give one answer.

**Read first.** `crates/mzlab-core/src/rawreader.rs`, `vendor/opentfraw/src/reader.rs` (`open`), `crates/mzlab-core/src/readers.rs` (`tic_ms1`, `ScanEntry`), `crates/mzlab-desktop/src/idxbuild_nat.rs`, `crates/mzlab-desktop/src/natives.rs`, `mzlab/web/idx-worker.js`, `docs/agenti/tic-provisional.md`, `docs/agenti/map-loading.md`, `docs/agenti/thermo-speed.md`.

**Measures.** `crates/mzlab-core/examples/raw_times.rs` counts reads, blocks and bytes per phase: add the phase «early TIC» (open + `tic_ms1`) and report time, reads and distinct bytes before and after, on the `.raw` of the data repository when present and on a synthetic vendor reader. One row in `docs/agenti/measurements-speed.md`.

**Done means.**
- Bytes read before the early TIC at least halved on an Orbitrap file, and no read outside the scan index region and the file header (pinned by a test on a reader with counted reads; skipped without the data repository, plus a made-up reader in every run).
- The early TIC equals the TIC the index gives for the same scans, bit for bit, on every `.raw` of the data repository and on the made-up reader (`crates/mzlab-core/tests/fake_reader`); where a reader cannot say it, no early TIC rather than a different one.
- App: the early TIC is on the progress board before the hashing thread and the decoding start (test with a slowed source). Site unchanged in behaviour, same bytes.
- CLI leg with parity test. The `.mzidx` bytes do not change. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
