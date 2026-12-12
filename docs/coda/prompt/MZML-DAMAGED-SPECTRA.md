Read docs/coda/BRIEF.md.

# MZML-DAMAGED-SPECTRA: an mzML with a few damaged spectra opens, the damage counted

**Goal.** An mzML whose spectra are damaged one by one opens with everything else, the same way in the site, the app and the CLI (owner's rule, 11 Dec 2026: a damaged file is flagged clearly and opened with what is readable). Today one bad spectrum refuses the whole file.

**Cases.** NaN or infinite m/z or intensity points (a Waters export: NaN in most spectra, `err.file.nonFinite`); two arrays of different lengths (`err.file.mzmlLengths`); broken base64 (`err.file.base64`); broken zlib (`err.file.zlib`); a Numpress array that does not decode (`err.file.numpress`); the same in a chromatogram (`err.file.nonFiniteTrace`).

**Read first.** `docs/agenti/mzml-matrix.md`, `docs/agenti/readers-open.md`, `crates/mzlab-core/src/mzml.rs` (`parse_loop`, `Losses`), `mzml/peaks.rs` (`assemble`), `mzml/help*` (helper workers: errors come back in order), `readers/skips.rs` (`Skips`, `SPECTRUM_DAMAGED` = `warn.file.damaged`, already used by the vendor readers: the spectrum stays as a row with no points), `readers_finite.rs`, `scantable.rs` (`finished`: NaN RT or TIC in a header).

**Do.**
1. Engine: a spectrum whose arrays fail with a `damages_one` error becomes the header with no points (never a valid Numpress array: today `err.file.numpress` is returned for every Numpress array, so first tell an unsupported or undecodable array from a decodable one and keep the existing Numpress reader for the valid ones); NaN/infinite points are dropped (m/z and intensity together, the rest kept); each such spectrum is counted. The table and the engine keep the same number of spectra (the index build compares them).
2. `Losses` of `parse_counted` carries the count with `warn.file.damaged` (truncated keeps priority); the CLI writes it on stderr and exits 3 like the readers; the site's loading row shows it (`lr.js`, same as "N scans missing").
3. A NaN RT or TIC in a header: the row keeps 0 and is counted, not a refusal.
4. Chromatograms: the same rule (points dropped or empty trace, counted).
5. The `.mzML` written from such a file (convert, "Download .mzML") is valid and says nothing false.

**Tests.** Synthetic files with each case (`tools/mzml_variants.py` or `MzmlWriter` then a byte edit): Rust tests on the engine and the table, the CLI exit code and key pinned, a wasm parity test (`tests/test_*_wasm.py` pattern) that the site gives the same rows, peaks and count. Update the matrix rows of `mzml-matrix.md`.

**Done means.** The five damaged cases open everywhere with the count shown; a whole file still opens bit-identical to before.

**Out of scope.** Vendor readers' NaN rule (`readers_finite.rs`): a separate row if wanted; broken XML outside the spectra (`MZML-XML-RESYNC`).

**Follow-ups.** Closing step of the brief.
