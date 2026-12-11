Read docs/coda/BRIEF.md.

# MZML-STANDARD-AUDIT: every part of mzML 1.1 read, kept or said not to be

**Goal.** The owner wants every mzML feature supported. Walk the mzML 1.1.1 specification (https://www.psidev.info/mzml, schema `mzML1.1.0.xsd` and the mapping file of the semantic validator) section by section and record for each element and the main PSI-MS terms what mzLab does: read and used, kept in the written mzML, or dropped. Then implement the gaps that change results.

**Known candidates.** Ion mobility per scan (`MS:1002476` drift time, `MS:1002815` inverse reduced mobility, `MS:1001581` FAIMS compensation voltage: one file of several CVs should split like polarity) and as an array (`MS:1002893`, read but unused); `scanList` combinations (`MS:1000571` sum); several `scan`s per spectrum; `product` isolation windows (SRM Q3 in spectra); `scanSettings`, `sampleList`, several `sourceFile`s, `dataProcessing` chains (passed to the written mzML: `raw-not-extracted.md`); spectra with only an m/z array or extra arrays (charge, noise, baseline: `MS:1002742`..); chromatograms of other kinds (pressure, flow, temperature, emission); `MS:1000796` titles; non-UTF-8 encodings declared in the XML prolog.

**Read first.** `docs/studies/MZML_ANY_FILE_STUDY.md`, `docs/agenti/mzml-matrix.md`, `crates/mzlab-core/src/spechead.rs`, `scantable/`, `mzml/build.rs`, `mzmlwrite/`.

**Do.** A study PR: `docs/studies/MZML_STANDARD_AUDIT.md` with the table, synthetic fixtures for each gap, and one queue row with a full prompt per gap that changes results (rule 8 of `CODA.md`).

**Done means.** The table covers every element of the schema; each gap is fixed or has its row.

**Out of scope.** mzMLb, mzData, zstd and IM/DIA (their rows).

**Follow-ups.** Closing step of the brief.
