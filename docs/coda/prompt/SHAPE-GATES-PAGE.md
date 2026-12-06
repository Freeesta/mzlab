Read docs/coda/BRIEF.md.

# SHAPE-GATES-PAGE: the page's automatic integrations get fields for the shape gates

**Goal.** The «Integrate all peaks» dialog (`integra-tutti.js`, `QUALITA.lrAuto`) and the all-files auto mode (`api/manauto`) get three optional fields: `min_half`, `max_fwhm`, `max_asym` (empty or 0 = off), and a forced peak is drawn and listed as forced with its failed check.

**Why.** Since SHAPE-GATES-LR the engine takes the gates on every surface (`lr_auto_integrate` slots 7-9, `--params` keys of `manint::auto_text`), but the page sends none, so a page user cannot use them.

**Read first.** `docs/agenti/value-states.md` (gates), `crates/mzlab-wasm/src/peak_area.rs` (`lr_auto_integrate`, `manual_auto`), `mzlab/web/qualita.js` (`lrAuto`), `mzlab/web/integra-tutti.js`.

**Already on main (re-check before coding).** The engine side, its parity tests and the CLI routes (`peak auto-lr --set`, `peak table --auto --params`). No Rust change should be needed.

**Done means.** 1. Fields through `lang/` keys, defaults off, page bytes unchanged when empty. 2. A forced peak is visibly forced with its check. 3. An e2e test with synthetic data. 4. The `.wasm` size line, if any.

**Out of scope.** New CLI flags or catalog entries; changing defaults.

**Follow-ups.** Closing step of the brief.
