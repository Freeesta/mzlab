Read docs/coda/BRIEF.md.

# LIB-ISOMER-COMPARE: Compare two or three close candidates on one mirror

**Goal.** When the top candidates score within a small margin, let the user pick 2–3 of them; the mirror shows the spectrum against each and colours only the discriminating peaks: present in the spectrum and in A but not in B, and strong peaks of B missing from the spectrum.

**Why.** Positional isomers with near-identical scores cannot be judged one at a time.

**Read first.** `docs/agenti/spectral-match.md`, `mzlab/web/ident-pannello.js` (the «Libraries» tab after the redesign chosen by the owner on 11 Dec 2026), `mzlab/web/libreria.js` (`mirror`), `crates/mzlab-lib/src/scores.rs` (`match_peaks`).

**Done means.** 1. The discriminating sets are computed by the engine (wasm and CLI). 2. Colours from CSS variables, colour-blind safe, data table. 3. e2e with two synthetic isomers.

**Out of scope.** MCS or structure overlays (owner's evaluation 11 Dec 2026: not now).

**Follow-ups.** Closing step of the brief.
