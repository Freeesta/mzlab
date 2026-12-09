Read docs/coda/BRIEF.md.

# THERMO-SPS-PRECURSOR: An SPS-MS3 spectrum lists its MS2 precursor, as msconvert does

**Goal.** The mzML of an SPS-MS3 spectrum (Eclipse, Lumos, TMT workflows) lists the MS2 precursor of the chain as msconvert does; the SPS ions of the trailer stay in the file as userParams. Now mzLab writes one precursor per SPS ion. Owner's choice, 9 Dec 2026: follow msconvert, keep the SPS ions as extra information.

**Why.** Orbitrap study, Eclipse FAIMS SPS-MS3 file: every MS3 spectrum differs from msconvert in isolation target, selected ion and number of precursors. TMT quantification tools read the MS2 precursor to link the MS3 reporter ions to the peptide.

**Read first.** `crates/mzlab-core/src/rawreader/extra.rs` (`precursors`), `vendor/opentfraw/src/mzml.rs` (`sps_masses`), `docs/agenti/readers-module.md`.

**Done means.** 1. The precursor list is the chain as msconvert writes it and the SPS ions are userParams of the spectrum, documented in the area doc. 2. Unit tests with invented chains. 3. The Eclipse fixture equals msconvert on the MS3 precursor fields. 4. Files without SPS are unchanged.

**Out of scope.** Reporter-ion quantification.

**Follow-ups.** Closing step of the brief.
