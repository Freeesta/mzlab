Read docs/coda/BRIEF.md.

# HR-PROFILE-GUARD

**Goal.** A high-resolution profile file is centroided or flagged before detection.

**Why.** `centroid_wanted` (`crates/mzlab-feat/src/lrscreen.rs`) is false for every high-resolution file; a profile Q-TOF or Orbitrap mzML is cut in 4 ppm channels on raw profile points. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/lrscreen.rs`, `steps/detect.rs` (`centroid`), `crates/mzlab-core/src/centroids/`, `docs/agenti/mzfeat.md`.

**Scope.**
- First measure: synthetic HR profile peak (40 ppm FWHM, 2 mDa sampling), how many features come out.
- If more than one: `centroid` auto also for high resolution, or a warning key with the profile share; the log names the choice.

**Done means.** measurement in the PR body; test pins the chosen behaviour; parity. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
