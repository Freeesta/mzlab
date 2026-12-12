Read docs/coda/BRIEF.md.

# THERMO-MZML-REST: the last Thermo mzML header and filter details

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/THERMO-MZML-REST.md`; read it first.

1. **THERMO-SCAN-TERMS-REST**: The mzML of a `.raw` still lacks, against msconvert: (1) mass resolving power (MS:1000800) on LTQ Orbitrap and some Q Exactive files whose trailer has no `Orbitrap Resolution:`/`FT Resolution:` (msconvert finds the value elsewhere: scan event, method or status log; find where); (2) the `peak intensity` (MS:1000042) of the selected ion, which msconvert writes on every MS2; (3) the PDA spectra of files with a PDA detector; (4) ion injection time on LTQ FT / LTQ Orbitrap XL (other trailer label or type; the Orbitrap study saw it missing). Write each as msconvert does, from the file only.
2. **THERMO-FILTER-REST**: Three leftovers of THERMO-FILTER-FLAGS: 1. an earlier step of an MSn chain activated by proton transfer is written `<mz>@ptr<energy>` (now the step has no activation clause); 2. a Stellar file writes its m/z with 4 decimals (the model is not in the registry of `vendor/opentfraw/src/device.rs`, so it takes the 2 decimals of the LTQ family); 3. a GC TSQ 9000 full-scan file gets a filter (`+ c EI Full ms [low-high]`, 3 decimals), now none is written.

**Read first.** `docs/coda/parti/THERMO-MZML-REST.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: THERMO-MZML-REST`.
