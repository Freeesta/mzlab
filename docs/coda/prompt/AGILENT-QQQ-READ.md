Read docs/coda/BRIEF.md.

# AGILENT-QQQ-READ: Agilent QqQ scans and block formats like msconvert

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/AGILENT-QQQ-READ.md`; read it first.

1. **AGILENT-QQQ-SPECTRA**: The LC triple-quad runs of the pwiz reference data (mzlab-dati `dati/formati/aperti/lettori_open_test/pwiz/Reader_Agilent_Test.data.tar.bz2`, with the mzML that ProteoWizard made) give 0 spectra in mzLab where msconvert writes them: `Thyrxox 5 TS Diff Scan B.d` 233 spectra (82 MS1, 151 MS2 product ion, 16 of them empty), `GFb_4Scan_TimeSegs_1530_100ng.d` 182 (63 MS1, 119 MS2). mzLab only makes the SRM chromatograms (`file info`: kind mrm, scans 0). Write the full-scan and product-ion scans of a QqQ as spectra (level, polarity, precursor, CE, scan window), keeping the MRM visits as chromatograms.
2. **AGILENT-FMT-BLOCKS**: Four runs of the pwiz reference data (mzlab-dati `dati/formati/aperti/lettori_open_test/pwiz/Reader_Agilent_Test.data.tar.bz2`) are refused with `err.file.agilent`: `RS080806_APCI_PIscan_CE35.d` and `RS080906_MMI_PIscan_CE35_250ms.d` ("22012 bytes for 5501 points of format 2", i.e. 4 bytes per point + 8), `RS080806_NL_448.2_001.d` ("28012 bytes for 7001 points of format 2"), `reserpine-MS2sim-010.d` ("8 bytes for 1 points of format 3"). msconvert reads them (170 and 337 spectra for the two PIscan runs; NL and MS2sim give only chromatograms). Decode these layouts (precursor-ion scan, neutral loss, MS2 SIM) and write what msconvert writes.

**Read first.** `docs/coda/parti/AGILENT-QQQ-READ.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: AGILENT-QQQ-READ`.
