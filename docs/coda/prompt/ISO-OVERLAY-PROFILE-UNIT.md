Read docs/coda/BRIEF.md.

# ISO-OVERLAY-PROFILE-UNIT

**Goal.** On profile scans the owner should also see the theoretical envelope. `isofit_peaks.rs` already walks the apexes: add to the answer the full width at half height it measures on the most intense paired peak (`kind.fwhm_da`, null on centroids; schema additive), then `iso-overlay.js` draws the Gaussian sum of the sticks at that width with `scale.factor` (unit resolution; high resolution keeps the width of the form). The page must then send the profile points (`d.pmz`/`d.py`) with `kind` `profile` instead of its centroids, and the labels must still match the m/z labels of the panel: measure both ways on the synthetic profile file (`P_FullMass`) and state the difference in the PR.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** `e2e_iso_overlay.py` has a profile-line step and the legend logs the width used.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
