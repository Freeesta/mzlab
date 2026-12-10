Read docs/coda/BRIEF.md.

# AGILENT-QQQ-SPECTRA: Agilent QqQ full-scan and product-ion spectra

**Goal.** The LC triple-quad runs of the pwiz reference data (mzlab-dati `dati/formati/aperti/lettori_open_test/pwiz/Reader_Agilent_Test.data.tar.bz2`, with the mzML that ProteoWizard made) give 0 spectra in mzLab where msconvert writes them: `Thyrxox 5 TS Diff Scan B.d` 233 spectra (82 MS1, 151 MS2 product ion, 16 of them empty), `GFb_4Scan_TimeSegs_1530_100ng.d` 182 (63 MS1, 119 MS2). mzLab only makes the SRM chromatograms (`file info`: kind mrm, scans 0). Write the full-scan and product-ion scans of a QqQ as spectra (level, polarity, precursor, CE, scan window), keeping the MRM visits as chromatograms.

**Read first.** `docs/agenti/agilent-lcms.md`, `crates/mzlab-core/src/agilent_ext/lcms.rs` (`is_mrm`, `has_spectrum`), `reader.rs`, `docs/agenti/reader-coverage.md`.

**Measure.** Untar to a scratch folder; `mzlab-cli file convert` each `.d`; compare spectrum count, levels, times, points and m/z/intensity with the reference mzML (`tools/external_reference.py` or a small script).

**Done means.** Same spectrum count and ids order as msconvert on both runs; synthetic fixture with a QqQ full scan + product ion in `tools/agilent_sintetico.py` or `agilent_synth`; parity site/app; `python3 tools/pre_pr.py` green; no value from private data in the repo (the pwiz files are public test data).

**Out of scope.** The format 2/3 block sizes (AGILENT-FMT-BLOCKS).

**Follow-ups.** Closing step of the brief.
