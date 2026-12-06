Read docs/coda/BRIEF.md.

# DIG-GATES-PAGE: the Dig settings of the page take the shape gates

**Goal.** The Dig settings panel of the site and the app offer `min_half`, `max_fwhm`, `max_asym` (advanced, 0 = off) beside `min_snr`, `max_fwhm_s`, `min_points`, and the Dig view shows `shape_checks` of a forced point.

**Why.** Since SHAPE-GATES-DIG the engine (`lr::plan::gates`, `peakchk::judge_gated`) and `tp.dig_lr` take the gates, but the page's own Dig sends only the keys it has fields for.

**Read first.** `docs/agenti/value-states.md` (Dig gates line), `crates/mzlab-feat/src/legacy/lr/plan.rs` (`settings`, `gates`), the page code that builds the Dig settings JSON (`grep -n min_snr mzlab/web/*.js`).

**Done means.** Fields through `lang/` keys; defaults off send nothing new (bytes unchanged); e2e on the synthetic series; no `.wasm` growth (the engine is already there).

**Out of scope.** Engine changes.

**Follow-ups.** Closing step of the brief.
