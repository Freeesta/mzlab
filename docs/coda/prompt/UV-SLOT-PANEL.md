Read docs/coda/BRIEF.md.

# UV-SLOT-PANEL: Open the UV-Vis slot spectrum in the UV panel

**Goal.** A button on the UV-Vis slot of the feature view opens the spectrum of that feature (the `feature-uv/1` `spectrum`, and the difference when a blank was chosen) in the `uv-spettro.js` panel of the main page, at the UV time of the apex, so the chemist can zoom it, read its data table (key T) and trace a wavelength.

**Why.** FEATURE-UV drew the slot with its own small SVG because `uv-spettro.js` draws a `spec` panel of the main page, linked to a source chromatogram, and cannot be mounted in the slot grid.

**Read first.** `docs/agenti/dad.md` (UV spectrum UI, UV-Vis slot of a feature), `mzlab/web/uv-spettro.js` (`open`, `draw`), `TP_Mine/js/48_tp_slots.js`.

**Already on main (checked 4 Dec, re-check before coding).** `table uv`, `feature-uv/1`, the slot with its chart and the `api/pdauv` route.

**Done means.** 1. The button opens the panel for the file chosen in the slot, at `rt_uv`, with the delay shown as in the slot. 2. A test in `tests_e2e/` opens the slot, presses the button and finds the panel. 3. No new Rust bytes: the panel reads the matrix as it does today.

**Out of scope.** Peak purity algorithms; changing `feature-uv/1`.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
