# AGILENT-QQQ-READ: parts

The full prompts of the rows merged into `AGILENT-QQQ-READ` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/AGILENT-QQQ-READ.md`.

## AGILENT-QQQ-SPECTRA: Agilent QqQ full-scan and product-ion spectra

**Goal.** The LC triple-quad runs of the pwiz reference data (mzlab-dati `dati/formati/aperti/lettori_open_test/pwiz/Reader_Agilent_Test.data.tar.bz2`, with the mzML that ProteoWizard made) give 0 spectra in mzLab where msconvert writes them: `Thyrxox 5 TS Diff Scan B.d` 233 spectra (82 MS1, 151 MS2 product ion, 16 of them empty), `GFb_4Scan_TimeSegs_1530_100ng.d` 182 (63 MS1, 119 MS2). mzLab only makes the SRM chromatograms (`file info`: kind mrm, scans 0). Write the full-scan and product-ion scans of a QqQ as spectra (level, polarity, precursor, CE, scan window), keeping the MRM visits as chromatograms.

**Read first.** `docs/agenti/agilent-lcms.md`, `crates/mzlab-core/src/agilent_ext/lcms.rs` (`is_mrm`, `has_spectrum`), `reader.rs`, `docs/agenti/reader-coverage.md`.

**Measure.** Untar to a scratch folder; `mzlab-cli file convert` each `.d`; compare spectrum count, levels, times, points and m/z/intensity with the reference mzML (`tools/external_reference.py` or a small script).

**Done means.** Same spectrum count and ids order as msconvert on both runs; synthetic fixture with a QqQ full scan + product ion in `tools/agilent_sintetico.py` or `agilent_synth`; parity site/app; `python3 tools/pre_pr.py` green; no value from private data in the repo (the pwiz files are public test data).

**Out of scope.** The format 2/3 block sizes (AGILENT-FMT-BLOCKS).

**Follow-ups.** Closing step of the brief.

## AGILENT-FMT-BLOCKS: Agilent spectrum blocks of format 2 and 3 with other sizes

**Goal.** Four runs of the pwiz reference data (mzlab-dati `dati/formati/aperti/lettori_open_test/pwiz/Reader_Agilent_Test.data.tar.bz2`) are refused with `err.file.agilent`: `RS080806_APCI_PIscan_CE35.d` and `RS080906_MMI_PIscan_CE35_250ms.d` ("22012 bytes for 5501 points of format 2", i.e. 4 bytes per point + 8), `RS080806_NL_448.2_001.d` ("28012 bytes for 7001 points of format 2"), `reserpine-MS2sim-010.d` ("8 bytes for 1 points of format 3"). msconvert reads them (170 and 337 spectra for the two PIscan runs; NL and MS2sim give only chromatograms). Decode these layouts (precursor-ion scan, neutral loss, MS2 SIM) and write what msconvert writes.

**Read first.** `docs/agenti/agilent-lcms.md`, `crates/mzlab-core/src/agilent_ext/lcms.rs` (`read_points_ext`), the reference mzML of each run.

**Done means.** The four runs open; spectra and chromatograms equal to the reference mzML in count, times, m/z and intensity (or a stated, measured difference); synthetic fixtures for each new layout; parity site/app; `python3 tools/pre_pr.py` green.

**Out of scope.** QqQ full-scan/product-ion listing (AGILENT-QQQ-SPECTRA).

**Follow-ups.** Closing step of the brief.
