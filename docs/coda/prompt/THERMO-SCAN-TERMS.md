Read docs/coda/BRIEF.md.

# THERMO-SCAN-TERMS: The per-scan terms msconvert writes for a Thermo file

**Goal.** The mzML written from a Thermo `.raw` carries, for each spectrum, the terms msconvert writes and mzLab does not: mass resolving power (MS:1000800, from the trailer's `Orbitrap Resolution:`/`FT Resolution:`, now only the userParam `opentfraw.resolution`), lowest and highest observed m/z (MS:1000528, MS:1000527), preset scan configuration (MS:1000616); `fileContent` lists every kind of spectrum the file has, not only MS1; ion injection time also on LTQ FT and LTQ Orbitrap XL (their trailer label differs).

**Why.** Orbitrap study, comparison with msconvert on 24 reference files and 11 public Orbitrap files: these are the header terms still missing. The resolving power is the one users ask for; `crates/mzlab-core/src/scantable/rows.rs` already reads MS:1000800 when present.

**Read first.** `docs/agenti/readers-module.md`, `crates/mzlab-core/src/rawreader/extra.rs` (`scan_extra`), `crates/mzlab-core/src/rawreader/header.rs`, `crates/mzlab-core/src/mzmlwrite`. Accessions against the current `psi-ms.obo`.

**Done means.** 1. Each term is written with its exact accession and unit, in the same place msconvert puts it. 2. `tools/external_reference.py` compares them (add the fields) and is green on the reference files of the data repository. 3. Unit tests with invented values. 4. `crates/mzlab-core/tests/raw_equivalence.rs` re-pinned on up-to-date main plus the change (it needs the data repository; `RAW_EQ_PRINT=1`). 5. The `lettori-thermo` module stays under its cap or takes one logged step from the CI line.

**Out of scope.** PDA/UV spectra of a Thermo file (a separate row if wanted); terms that need a value mzLab cannot read.

**Follow-ups.** Closing step of the brief.
