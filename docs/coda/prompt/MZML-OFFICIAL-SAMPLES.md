Read docs/coda/BRIEF.md.

# MZML-OFFICIAL-SAMPLES: the PSI sample files as tests

**Goal.** The psidev.info mzML page lists official samples: `tiny1.mzML1.1.0.mzML`, `tiny1.mzData1.05.xml`, `tiny1.mzXML2.0.mzXML`, `tiny1.mzXML3.0.mzXML` (same data), `small.pwiz.1.1.mzML`, `small_zlib.pwiz.1.1.mzML` (zlib, 32-bit), `small_miape.pwiz.1.1.mzML` (MIAPE fields), a PDA example (Steffen Neumann), the Proteios samples, and the HUPO-PSI/mzML `examples/` (1.0.0 and the 0.9x drafts). Each opens with known counts in site, app and CLI, and the tiny1 family gives the same spectra in every format.

**Read first.** `docs/studies/MZML_ANY_FILE_STUDY.md`, `docs/agenti/mzml-matrix.md`, `docs/agenti/reference-library.md` (big or licence-bound files go to the library, never to git).

**Do.** Add them to the reference library (`tools/library.py add`, from a session that can upload) or fetch them at test time from pinned URLs; expected counts and a hash per file in a JSON next to the test; a Rust test per family plus a wasm parity test; the mzML 1.0.0 differences from 1.1 (precursor and acquisition layout) checked and fixed if needed. mzData waits for `MZDATA-READ`.

**Done means.** All official samples in the test set and green (mzData after its row).

**Out of scope.** Reading mzData itself (`MZDATA-READ`).

**Follow-ups.** Closing step of the brief.
