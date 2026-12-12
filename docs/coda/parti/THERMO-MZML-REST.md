# THERMO-MZML-REST: parts

The full prompts of the rows merged into `THERMO-MZML-REST` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/THERMO-MZML-REST.md`.

## THERMO-SCAN-TERMS-REST: the Thermo per-scan terms still missing after the first pass

**Goal.** The mzML of a `.raw` still lacks, against msconvert: (1) mass resolving power (MS:1000800) on LTQ Orbitrap and some Q Exactive files whose trailer has no `Orbitrap Resolution:`/`FT Resolution:` (msconvert finds the value elsewhere: scan event, method or status log; find where); (2) the `peak intensity` (MS:1000042) of the selected ion, which msconvert writes on every MS2; (3) the PDA spectra of files with a PDA detector; (4) ion injection time on LTQ FT / LTQ Orbitrap XL (other trailer label or type; the Orbitrap study saw it missing). Write each as msconvert does, from the file only.

**Why.** Follow-up of the first pass (PR "Thermo mzML: per-scan terms as msconvert writes them"): CLAUDE.md wants every mzML mzLab writes complete.

**Read first.** `docs/agenti/readers-module.md` (per-scan terms), `crates/mzlab-core/src/rawreader/extra.rs` (`scan_terms`), `vendor/opentfraw/src/reader.rs` (`ScanParams`, `StatusLogEntry`), `tools/external_reference.py` (`scan_terms`). References: msconvert mzML of the public Thermo files in the data repository (`dati/riferimenti_msconvert/formati/thermo/`, `dati/formati/aperti/lettori_open_test/pwiz/Thermo/`).

**Done means.** 1. Each term found in the file and written with its accession, or the PR says why it cannot be. 2. `tools/external_reference.py` compares the new terms and stays green. 3. Unit tests with invented values. 4. `crates/mzlab-core/tests/raw_equivalence.rs` re-pinned on up-to-date main plus the change. 5. `python3 tools/pre_pr.py` green.

**Out of scope.** Filter tokens (THERMO-FILTER-FLAGS), SPS precursors (THERMO-SPS-PRECURSOR), SIM scans as chromatograms.

**Follow-ups.** Closing step of the brief.

## THERMO-FILTER-REST: The last differences of the Thermo scan filter from msconvert

**Goal.** Three leftovers of THERMO-FILTER-FLAGS: 1. an earlier step of an MSn chain activated by proton transfer is written `<mz>@ptr<energy>` (now the step has no activation clause); 2. a Stellar file writes its m/z with 4 decimals (the model is not in the registry of `vendor/opentfraw/src/device.rs`, so it takes the 2 decimals of the LTQ family); 3. a GC TSQ 9000 full-scan file gets a filter (`+ c EI Full ms [low-high]`, 3 decimals), now none is written.

**Why.** After THERMO-FILTER-FLAGS these are the only filters that differ from msconvert on the 24 reference files of the data repository: one MS3 spectrum, three Stellar spectra, every spectrum of one GC file.

**Read first.** `docs/agenti/readers-module.md` (Thermo filter flags), `vendor/opentfraw/src/scan_filter.rs`, `vendor/opentfraw/src/reaction.rs` (`Reaction::activation`: the code of each step), `vendor/opentfraw/src/device.rs`. Reference files in the data repository: `dati/riferimenti_msconvert/formati` and `dati/formati/aperti/lettori_open_test/pwiz/Thermo`.

**Done means.** 1. Each of the three is fixed or shown not decidable from the file, with the evidence in the PR. 2. Unit tests with invented bytes. 3. `tools/external_reference.py` green; the filters of the reference files equal msconvert's on every spectrum. 4. Files that already matched keep the same bytes.

**Out of scope.** Scan rates other than `t` and `r`.

**Follow-ups.** Closing step of the brief.
