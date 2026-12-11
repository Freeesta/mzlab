Read docs/coda/BRIEF.md.

# LIB-ANALOG-MODE: Exact / Analog switch in the library tab with the mass shift named

**Goal.** The tab only runs the identity search. Add a two-state switch Exact | Analog next to «Search». Analog uses the existing `analogs` (hybrid in ±200 Da, then modified cosine) and adds a Δm/z column; the shift is named with `COMMON_DELTAS` / `delta_formulas` (e.g. +O, −CH2, +GlcA) and the mirror draws the shifted pairs dashed, as «What is it?» does.

**Why.** Transformation products and metabolites are found by analogs; a bare score does not say what changed.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria-worker.js`. `crates/mzlab-lib/src/search.rs` (`analogs`), `crates/mzlab-feat/src/attributio/review/matching.rs` (`COMMON_DELTAS`).

**Done means.** 1. The names of the shift come from the engine (no JS table). 2. Modified cosine is the sort key in Analog, entropy in Exact; both columns tooltip-explained. 3. CLI route has the same mode (`--mode analog`). 4. e2e with a synthetic library holding a +O analog.

**Out of scope.** Open searches on the whole index.

**Follow-ups.** Closing step of the brief.
