Read docs/coda/BRIEF.md.

# COMPOSITION-PREP-ENGINE: spectrum preparation of the elemental composition in Rust

**Goal.** What the elemental-composition panel does to a spectrum before it asks the engine (centroiding, S/N cut, observed M+1/M and M+2/M, minimum-fit filter) is done by the Rust engine from parameters, so the CLI gives the same candidate list from the same spectrum.

**Why.** Audit C, rule "all logic in Rust" and parity, on origin/main `fef1f149`. `api/composition` receives numbers already prepared by JavaScript (`crates/mzlab-core/src/comproute.rs:68-69` reads `m1`, `m2`):
- `mzlab/web/composizione.js:17-23` `observed`: M+1/M and M+2/M at `mz + 1.0033548` and `+ 2.0067096` within 0.006 Da (the engine's step is `C13_STEP` 1.003355, `crates/mzlab-core/src/elements.rs:32`).
- `:42-52` `centroidMax` (parabolic centroiding), `:54` `snKeep` (noise = median of the positive intensities), `:55` `prepSpec`.
- `:57-64` `scoreParams` builds `obs` and `frags` from the prepared peaks; `:67` `afterFit` drops candidates under the minimum spectral fit after the engine answered.
- Callers: `composizione.js:71,129`, `mzlab/web/elementare-pannello.js:113`.
- No test compares these steps with Rust; a CLI run on the raw spectrum cannot reproduce the panel's list.

**Read first.** `docs/agenti/high-resolution.md` line 13 only; `mzlab/web/composizione.js:15-70`; `crates/mzlab-core/src/comproute.rs`; the CLI route of the composition (find it with `mzlab-cli commands --json`; if there is none, adding it is part of this task, `docs/agenti/cli-agenti.md`).

**Done means.**
- The route takes the raw spectrum (or its reference) plus `cent`, `sn`, `minfit` and the isotope tolerance; the engine centroids, cuts, measures M+1/M and M+2/M and filters. Constants come from `elements.rs`. The answer names what was applied (peaks kept, noise level, observed ratios).
- The page sends parameters only; `observed`, `centroidMax`, `snKeep`, `afterFit` are gone from `composizione.js` (the form shows the engine's observed ratios).
- CLI: the same parameters with `--json`, stable keys, catalogs and schema regenerated; compact `commands --json` inside its guard (`tools/controlla.py`).
- Parity test site = app = CLI, byte for byte, on a synthetic profile spectrum with an isotope pattern and noise, with `cent=max` and `sn>0`. Golden: the old JavaScript numbers on that spectrum; a difference (the 13C step) is stated with numbers in the PR body. The parity test does not exist on `fef1f149`.
- `docs/agenti/high-resolution.md` updated; `python3 tools/pre_pr.py` green; wasm caps not raised.

**Out of scope.** The composition search and the scores themselves; the presets of the form; PFAS (already in the engine).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
