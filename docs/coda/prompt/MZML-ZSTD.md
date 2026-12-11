Read docs/coda/BRIEF.md.

# MZML-ZSTD: mzML arrays compressed with zstd (PSI-MS 2025 terms)

**Goal.** OpenMS 3.5 writes binary arrays with `MS:1003780` zstd compression, `MS:1003781` byte-shuffled zstd and `MS:1003782` dictionary-encoded zstd. mzLab reads them today as plain bytes (`err.file.mzmlLengths`). Read them in the site, the app and the CLI.

**Read first.** `docs/studies/MZML_ANY_FILE_STUDY.md`, `crates/mzlab-core/src/mzmlarray.rs` (decode, `Inflate`), `numarray.rs`, the CV definitions of the three terms (psi-ms.obo on GitHub, HUPO-PSI/psi-ms-CV) for the shuffle and dictionary layouts, OpenMS `src/openms/source/FORMAT/MSNumpressCoder.cpp`/`Base64.cpp` for what it writes, its test file `src/tests/class_tests/openms/data/MzMLFile_zstd.mzML`. `ruzstd` is already an optional dependency of `mzlab-lettori`.

**Do.** Decode in the core (pure Rust, `ruzstd` or equal), bounded like zlib (`budget::undeclared_inflate`); unknown compression terms become `err.file.mzmlCompression` naming the term, never read as plain. The `.wasm` modules that read mzML grow: measure each in CI and keep inside the per-PR rule of `docs/agenti/wasm-caps.md`, else put the decoder in a lazy module and say so. mzLab keeps writing zlib/Numpress.

**Tests.** Synthetic arrays compressed in the test (all three forms), the OpenMS file as an optional real case, parity site/app/CLI.

**Done means.** The OpenMS zstd example opens with the reference counts and values everywhere.

**Out of scope.** Writing zstd; the ion-mobility compressions of `MZML-IM-DIA`.

**Follow-ups.** Closing step of the brief.
