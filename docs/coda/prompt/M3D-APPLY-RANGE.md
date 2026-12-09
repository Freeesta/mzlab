Read docs/coda/BRIEF.md.

# M3D-APPLY-RANGE: check the typed m/z range of the 3D viewer

**Goal.** In the 3D study a scripted run typed RT 13-16.5 and m/z 120-220 in the side panel and pressed Apply: RT applied, m/z stayed 120-480.8 (grid 200 x 361). It may be a script artefact (fill without the event the field listens to) or a real bug.

**Do.** Reproduce by hand-like input (type, Tab, Apply) on `FullScan-0min.mzML`. If real, fix it and add the e2e step; if not, close the row in the PR with the evidence.

**Read first.** `mappa3d.js` (`apply`, `rt0/rt1/mz0/mz1`), `e2e_mappa3d`.

**Done means.** The fix with its e2e step, or the row closed with the evidence in the PR.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
