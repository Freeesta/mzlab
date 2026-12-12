Read docs/coda/BRIEF.md.

# LIB-QUERY-CHECKS: Purity of the precursor and MS1 isotope check in the library tab

**Goal.** Show, next to the spectrum line of the «Libraries» tab, the purity of the precursor in its isolation window (amber when chimeric) and, per candidate, a small isotope badge: the fit of the candidate's formula to the MS1 pattern of the precursor.

**Why.** A co-isolated ion explains unmatched peaks in the mirror; a formula that does not fit the MS1 pattern (Cl, Br, S, large molecules) discards a candidate with a good MS2.

**Read first.** `crates/mzlab-cli/src/flow_chimeric.rs` (`fill_purity`, `spectra.chimeric@1`), `crates/mzlab-feat/src/ms2.rs` (purity), `crates/mzlab-core/src/isoscore.rs`, `mzlab/web/ident-pannello.js`, `docs/agenti/spectral-match.md`.

**Done means.** 1. Both numbers come from the engine functions above (no new algorithm), through the existing routes or one new route with CLI parity. 2. Short labels («Purity 94 %», isotope score) with the method in the tooltip. 3. HR only for the isotope badge; LR shows nothing (Principle 1). 4. e2e on synthetic data with a co-isolated ion.

**Out of scope.** New purity or isotope algorithms.

**Follow-ups.** Closing step of the brief.
