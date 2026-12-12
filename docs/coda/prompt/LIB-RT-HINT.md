Read docs/coda/BRIEF.md.

# LIB-RT-HINT: Retention hint for candidates in the library tab

**Goal.** Per candidate, a retention hint next to the RT of the peak: the predicted logP (Crippen, `mzlab-mol` `descr.rs`, from the SMILES of the library) when the library has no RT, ΔRT when the library or an in-house library has RT (`.mzlib` keeps an optional RT and the RI).

**Why.** It discards isomers that cannot elute at that time (a very polar compound at the end of a reversed-phase gradient).

**Read first.** `crates/mzlab-mol/src/descr.rs`, `rt.predict` in `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js`.

**Done means.** 1. Values from the engine, marked as predicted. 2. A short column or badge, the meaning in the tooltip. 3. Same values from the CLI route of LIB-PANEL-ENGINE. 4. e2e on synthetic data.

**Out of scope.** Training an RT model.

**Follow-ups.** Closing step of the brief.
