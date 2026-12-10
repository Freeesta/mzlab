Read docs/coda/BRIEF.md.

# AGILENT-FMT-BLOCKS: Agilent spectrum blocks of format 2 and 3 with other sizes

**Goal.** Four runs of the pwiz reference data (mzlab-dati `dati/formati/aperti/lettori_open_test/pwiz/Reader_Agilent_Test.data.tar.bz2`) are refused with `err.file.agilent`: `RS080806_APCI_PIscan_CE35.d` and `RS080906_MMI_PIscan_CE35_250ms.d` ("22012 bytes for 5501 points of format 2", i.e. 4 bytes per point + 8), `RS080806_NL_448.2_001.d` ("28012 bytes for 7001 points of format 2"), `reserpine-MS2sim-010.d` ("8 bytes for 1 points of format 3"). msconvert reads them (170 and 337 spectra for the two PIscan runs; NL and MS2sim give only chromatograms). Decode these layouts (precursor-ion scan, neutral loss, MS2 SIM) and write what msconvert writes.

**Read first.** `docs/agenti/agilent-lcms.md`, `crates/mzlab-core/src/agilent_ext/lcms.rs` (`read_points_ext`), the reference mzML of each run.

**Done means.** The four runs open; spectra and chromatograms equal to the reference mzML in count, times, m/z and intensity (or a stated, measured difference); synthetic fixtures for each new layout; parity site/app; `python3 tools/pre_pr.py` green.

**Out of scope.** QqQ full-scan/product-ion listing (AGILENT-QQQ-SPECTRA).

**Follow-ups.** Closing step of the brief.
