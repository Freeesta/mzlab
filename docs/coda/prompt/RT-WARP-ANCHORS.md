Read docs/coda/BRIEF.md.

# RT-WARP-ANCHORS

**Goal.** The RT correction finds its anchors on low-intensity instruments and says when it found too few.

**Why.** `anchors` (`crates/mzlab-feat/src/rtmap.rs`) needs a height ten times `min_height` (2e5, fixed for high resolution) in 75 % of the files; on a time-of-flight batch with blanks it returns nothing and `rt_warp` turns into no correction without a word. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/rtmap.rs`, `rtwarp.rs`, `recipe.rs`, `steps/table.rs` (`rt_warp`), `docs/agenti/mzfeat.md`.

**Scope.**
- Anchor height relative to the batch (a high percentile of the row heights), and presence counted over the non-blank files.
- Output: anchors found per file, and a warning key when the correction is off for lack of anchors.
- Synthetic batch with heights near 3e5 and 4 blanks of 12 files: anchors found, drift corrected.

**Done means.** test passes; parity site, app, CLI; changed fixtures listed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
