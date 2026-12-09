Read docs/coda/BRIEF.md.

# M3D-LAYOUT: a calmer 3D window

**Goal.** The 3D window has about 20 side controls in 4 groups, the XIC/spectrum insets cover the m/z axis title and ticks, the two-line hint at the bottom is cut by the time slider, and the read-out starts on an arbitrary cell ("intensity 0").

**Do.** (1) Side panel: visible by default only file, comparison, representation, height, background threshold, views; RT/m/z range, exaggeration, RT:m/z proportion, palette, light, floor, time plane, smoothing, histogram under a closed "More" group (state kept). (2) Move the XIC and spectrum insets into the side panel (or top-left of the scene) so no axis label sits under them; or keep axis labels out of the inset rectangle. (3) Hint line: one short line ("drag: rotate · ?: all gestures"), the full list in the existing ? sheet. (4) The cursor starts on the highest cell of the region. All text through `lang/en/m3d.js` keys; remove unused keys (`tools/controlla_i18n.py`).

**Read first.** `docs/agenti/map-3d.md`, `mappa3d.js`, `lang/en/m3d.js`, `docs/agenti/accessibility.md`, tests `e2e_mappa3d`, `e2e_pannelli2`, `e2e_mappa_nav3d`.

**Done means.** Screenshots before/after in the PR; tests updated for moved controls (list each changed test in the PR); keyboard and screen-reader access unchanged. Interface only.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
