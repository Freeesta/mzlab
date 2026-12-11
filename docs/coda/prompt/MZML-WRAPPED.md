Read docs/coda/BRIEF.md.

# MZML-WRAPPED: mzML inside .bz2, a one-file .zip and a double .gz

**Goal.** OpenMS and repositories serve `x.mzML.bz2`, `x.mzML.zip` (one entry, or a folder entry) and occasionally `x.mzML.gz.gz`. Open them directly in the site, the app and the CLI, as `.mzML.gz` is today.

**Read first.** `docs/studies/MZML_ANY_FILE_STUDY.md`, `docs/agenti/readers-open.md` (gzip section: streamed inflate on the site, spill on the app), `docs/agenti/INDICE.md` row of ZIP-OPEN (`.zip` of spectrometry files already lists members), OpenMS test files `MzMLFile_6_uncompressed.mzML.bz2`, `.bz2.gz`, `.gz.gz`, `Deisotoper_input1.mzML.zip`, `DirEntry.mzML.zip`, `MultiEntry.mzML.zip` (src/tests/class_tests/openms/data).

**Do.** bzip2 decoder in pure Rust (size measured against the module caps; lazy module if needed), nested wrappers peeled up to a small depth, a `.zip` with one mzML opened directly and one with several listed like ZIP-OPEN does. Errors name the layer that failed.

**Done means.** The six OpenMS files open (or list) with the counts of the plain file, site, app and CLI.

**Out of scope.** Archives with many vendor files (ZIP-OPEN already lists them).

**Follow-ups.** Closing step of the brief.
