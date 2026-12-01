Read docs/coda/BRIEF.md.

# MZML-DAD-TERMS: The optical (DAD) rows and the unit of a trace of an mzML read their terms like a spectrum

**Goal.** The UV rows of an mzML (`mzml_dad.rs`) and the unit of a chromatogram (`Mzml::chromatogram_unit`) use the shared head reader (terms from a param group, single-quoted attributes, the real time unit), as the chromatogram arrays now do.

**Why.** The same raw-text search of `accession="..."` remains there, so a file whose DAD arrays take their precision or zlib term from a param group is read as 64-bit float without zlib.

**Read first.** `docs/agenti/mzml-matrix.md`; `crates/mzlab-core/src/mzml_dad.rs` (`decode_with` calls, `attr(tag, "value")` and `attr(tag, "unitName")` for the row time); `mzmlhead.rs` (`decode_with`, `has_accession`, `chromatogram_unit`); the routine that is right: `mzml::trace_points`, `mzml::trace`.

**Evidence.** Read, not run; re-check every line before coding, and reproduce each first with a hand-written file (release CLI).
- `mzml_dad.rs:249,253` pass the text of the array head to `decode_with`, which asks `has_accession` for the number type and zlib.
- `mzml_dad.rs:239-240`: the time of a row comes from the first `value=`/`unitName=` in double quotes.
- `Mzml::chromatogram_unit` reads `unitName` of the arrays in double quotes only.

**Done means.** 1. Tests that fail today (if reproduced): the param-group, single-quote and millisecond twins of a DAD file give the same rows, times and unit as the inline minute file; a missing precision term is `err.file.mzmlPrecision`. 2. Then `decode_with` and `has_accession` have no caller left and go. 3. Parity: one twin in a wasm = CLI test, failing not skipping in CI. 4. Guards not raised (`python3 tools/controlla.py`), `.wasm` bytes before and after in the PR body.

**Out of scope.** Numpress fragments (NUMPRESS-PARAM-GROUPS); the `<spectrum` tag walk (MZML-TAG-WHITESPACE).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
