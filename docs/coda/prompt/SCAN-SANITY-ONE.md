Read docs/coda/BRIEF.md.

# SCAN-SANITY-ONE: one implausible scan never refuses the whole file

**Goal.** Owner's rule (11 Dec 2026): a file that is partly unreadable still opens with everything that can be read, with a clear note of what is missing. The tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`, cases T4 and T5) wrote 4 KB of junk bytes into the scan data of a library Thermo `.raw`: the reader decoded the damaged scan without complaint, and `file convert` then failed the whole file at the mzML check (`err.file.mzmlInvalid`, `mz.order`, exit 1), so every sound scan was lost for one bad one. The same holds by code for a single NaN or infinite value: `readers_finite.rs` turns it into `err.file.nonFinite`, which stops the read. Make one implausible scan a damaged scan: left out (or repaired where the repair is exact, see below), counted in `Losses` with its own cause key, never the end of the read.

**Read first.** `crates/mzlab-core/src/readers_finite.rs` (the guard every reader goes through), `crates/mzlab-core/src/readers/skips.rs` (`damages_one`, `Skips`), `crates/mzlab-core/src/readers/outcome.rs` (`Losses`), `crates/mzlab-core/src/mzml_validate/` (the check that fails today), the Astral fix in `vendor/opentfraw/src/scan_data.rs` (stable sort of a few reversed centroids, ASTRAL-MZ-ORDER).

**Do.**
1. In the `Finished` guard, check each spectrum before it leaves the reader: finite values, m/z ascending, m/z inside the scan's own range when the reader gives one (with a small margin), intensities not negative where the format cannot hold negatives, point count equal to what the index says when it says one. A spectrum that fails is `err.file.scanImplausible` with the scan id and the first failed check, so `damages_one` leaves it out and `losses` counts it (`warn.file.scanImplausible`).
2. Keep the Astral rule: a few neighbours in reverse order within a few mDa is the instrument's own output, sorted stably, not damage. State the threshold as a `--set` parameter with its default printed.
3. A NaN or infinite RT or TIC in the index keeps today's error only when it makes the index unusable; one bad row is left out and counted like a damaged scan.
4. Tests with synthetic data: a reader double whose scan k has junk (descending m/z, NaN, a value far outside the range) converts with the other scans, exit 3, the count and the key in `conversion/1`; the same bytes in site (wasm), app and CLI.

**Done means.** The two junk-byte cases of the study (rebuild them with `tools/tolerance_sweep.py` if TOLERANCE-SWEEP is merged, or by hand from library item `06c311d0aa3a3efa`, never committed) convert with all scans but the damaged ones, exit 3, a warning naming the scans. `python3 tools/pre_pr.py` green.

**Out of scope.** Damage that leaves a plausible scan (SILENT-DAMAGE-CHECKS). Unknown format versions (RAW-VERSION-NEAREST).

**Follow-ups.** Closing step of the brief.
