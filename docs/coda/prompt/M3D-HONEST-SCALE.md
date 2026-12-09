Read docs/coda/BRIEF.md.

# M3D-HONEST-SCALE: 3D heights up to the true maximum, a readable vertical axis

**Goal.** In `mzlab/web/mappa3d.js` `process()` the height reference `V.refv` is the 99.5th percentile of the non-zero cells and every value is `min(1, x / refv)`. On the public `FullScan-0min.mzML` the cut is about 70 times below the highest cell: all real peaks end at the same flat height and the noise looks as tall as them. The vertical axis then shows one label (the cut, not the maximum).

**Do.** (1) Height reference = the true maximum of the region (or of |A-B| for a comparison); no clipping. Keep linear, square root and log; make square root the default for a new user (keep a stored choice). (2) Vertical axis: zero plus 3-4 round values in data units (1, 2, 5 x 10^n) placed through the inverse of the height scale, the top label = the real maximum; never a lone tick. (3) The histogram and threshold keep working on the new reference: the threshold stays a fraction of the maximum, and its default is chosen so the LR example looks as before at the base (state the number in the PR). (4) Log the reference value in the read-out tooltip.

**Read first.** `docs/agenti/map-3d.md`, `mappa3d.js` (`process`, `scaleT`, `thr`, `overlay` vertical axis, `hist`), tests `e2e_mappa3d`, `e2e_mappa_nav3d`, `e2e_mappa_pda_3d`.

**Done means.** Before/after screenshots of the LR and HR examples in the PR (attach, do not commit); the highest cell reaches the top of the box; a test asserts `V.zmax` matches the scaled true maximum and the axis has at least 3 labels. Interface only: no engine, CLI or saved-byte change (state this in the PR).

**Out of scope.** Background removal defaults, layout, colours (later rows).

**Follow-ups.** Closing step of the brief.
