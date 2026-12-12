Read docs/coda/BRIEF.md.

# MZML-OUT-VALIDATE: mzLab's mzML checked by the current schemas and the PSI validators

**Goal.** Every mzML mzLab writes passes the current PSI schemas (main `mzML1.1.1.xsd`, index `mzML1.1.3_idx.xsd`; today `mzmlwrite/tests_xsd.rs` checks against 1.1.0 and the 1.1.2 index), the semantic validation of the latest mapping file and CV (which term may stand where), and the validators the PSI page names: OpenMS (`FileInfo -v` / `XMLValidator`) and the Java validator (HUPO-PSI/mzML on GitHub).

**Read first.** `crates/mzlab-core/src/mzmlwrite/tests_xsd.rs`, `mzml_validate/`, `docs/agenti/mzml-matrix.md`.

**Do.** 1. The xsd test on 1.1.1 + 1.1.3 idx (fetched into the cache as today), and no silent skip: the helper in `tests_xsd.rs` returns Ok when the schema download or `xmllint` fails, so a missing schema or tool must fail the test (an explicit opt-out variable for offline runs, never the default). 2. A tool (`tools/`) that runs the OpenMS and Java validators on the `convert` output of every synthetic family (Docker or a released binary; outside the CI if they cannot run there, with a weekly or manual workflow), and the semantic mapping check in Rust inside `mzml_validate` if it is small. 3. Fix every finding in the writer (same bytes site, app, CLI).

**Done means.** Both validators report no error on every family; the xsd test uses the current schemas and fails when the schema or `xmllint` is unavailable.

**Out of scope.** Validating third-party files (that is reading, `MZML-CORPUS-SWEEP`).

**Follow-ups.** Closing step of the brief.
