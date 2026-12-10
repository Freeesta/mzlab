Read docs/coda/BRIEF.md.

# THERMO-SCAN-TERMS-REST: the Thermo per-scan terms still missing after the first pass

**Goal.** The mzML of a `.raw` still lacks, against msconvert: (1) mass resolving power (MS:1000800) on LTQ Orbitrap and some Q Exactive files whose trailer has no `Orbitrap Resolution:`/`FT Resolution:` (msconvert finds the value elsewhere: scan event, method or status log; find where); (2) the `peak intensity` (MS:1000042) of the selected ion, which msconvert writes on every MS2; (3) the PDA spectra of files with a PDA detector; (4) ion injection time on LTQ FT / LTQ Orbitrap XL (other trailer label or type; the Orbitrap study saw it missing). Write each as msconvert does, from the file only.

**Why.** Follow-up of the first pass (PR "Thermo mzML: per-scan terms as msconvert writes them"): CLAUDE.md wants every mzML mzLab writes complete.

**Read first.** `docs/agenti/readers-module.md` (per-scan terms), `crates/mzlab-core/src/rawreader/extra.rs` (`scan_terms`), `vendor/opentfraw/src/reader.rs` (`ScanParams`, `StatusLogEntry`), `tools/external_reference.py` (`scan_terms`). References: msconvert mzML of the public Thermo files in the data repository (`dati/riferimenti_msconvert/formati/thermo/`, `dati/formati/aperti/lettori_open_test/pwiz/Thermo/`).

**Done means.** 1. Each term found in the file and written with its accession, or the PR says why it cannot be. 2. `tools/external_reference.py` compares the new terms and stays green. 3. Unit tests with invented values. 4. `crates/mzlab-core/tests/raw_equivalence.rs` re-pinned on up-to-date main plus the change. 5. `python3 tools/pre_pr.py` green.

**Out of scope.** Filter tokens (THERMO-FILTER-FLAGS), SPS precursors (THERMO-SPS-PRECURSOR), SIM scans as chromatograms.

**Follow-ups.** Closing step of the brief.
