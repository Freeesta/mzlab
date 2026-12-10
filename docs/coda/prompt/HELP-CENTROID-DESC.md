Read docs/coda/BRIEF.md.

# HELP-CENTROID-DESC

**Goal.** # HELP-CENTROID-DESC
**Goal.** The `description` of `features.detect.centroid` (`crates/mzlab-feat/src/steps/detect.rs`, `docs/schemi/steps-1.json`, `tools-1.json`, `tools-demo-1.json`) states the behaviour of HR-PROFILE-GUARD: auto centroids mostly-profile files at unit and at high resolution; on forces it for every file with profile scans; off keeps the profile points.
**Why.** HR-PROFILE-GUARD changed the behaviour, but `tests/test_flow_tooltip.py::test_cli_help_is_unchanged` pins every description to origin/main, so the old text ("High-resolution files are never centroided here") stayed; it is now false in `flow defaults` and the step help.
**Choice for the owner.** How a description may change on purpose: a named list of reworded keys in that test (title still checked), or comparing against a pinned snapshot file regenerated with a flag like `MZLAB_UPDATE_HELP`.
**Done means.** The description is true; the test still catches an accidental change; schemas regenerated with their tool (`MZLAB_UPDATE_STEPS=1`), the LLM replay `tests/data/assist/reg/fuori_tema.jsonl` re-recorded with `MZLAB_UPDATE_LLM=1`; `python3 tools/pre_pr.py` green.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A test proves it. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
