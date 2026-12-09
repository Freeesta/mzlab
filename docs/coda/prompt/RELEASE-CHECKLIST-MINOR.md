Read docs/coda/BRIEF.md.

# RELEASE-CHECKLIST-MINOR: hand checklist only for minor and major releases

**Goal.** `tools/gate_release.py` requires a `CHECKLIST-vX.Y.Z.md` in `docs/release/` with ticked boxes only when `Z == 0` (1.1.0, 2.0.0). A patch release (1.1.3) passes on the automatic checks alone.

**Why.** Weekly releases (owner decision, 8 Dec 2026) make a hand checklist per patch a step that checks nothing the gate does not already check, and it blocks unattended releases.

**Read first.** `tools/gate_release.py` (checklist check near line 147), `tests/test_cancello_rilascio.py`, `docs/release/CHECKLIST-TEMPLATE.md`, `docs/agenti/release.md`, the `release` skill, `.github/workflows/release.yml` (PR 4319 may have changed it: read `origin/main`).

**Scope.**
- The checklist check runs for `Z == 0` only; for a patch it prints `release checklist: skipped (patch release)` in the gate output, so the choice is logged.
- Read every item of `CHECKLIST-TEMPLATE.md`: an item that a script can check becomes a gate check (with `file:line` and remedy like the others); the rest stays in the template. List the moves in the PR body.
- Tests for both branches in `tests/test_cancello_rilascio.py`.
- Docs: `docs/agenti/release.md` and the skill.

**Done means.** Gate passes for a fake `1.0.9` without a checklist file and fails for `1.1.0` without one; `python3 tools/pre_pr.py` green.

**Out of scope.** Removing old checklist files.

**Follow-ups.** Closing step of the brief. Unblocks RELEASE-WEEKLY.
