Read docs/coda/BRIEF.md.

# STEP-DOC-LINES: 14 steps have no line in `cli-passi.md`

**Goal.** Every step has one line in `docs/agenti/cli-passi.md` and the docs name the right file.

**Why.** Parked finding of the CLI agent audit (PR #3879, `origin/main` 5c74fbf, synthetic data); re-check on the current `main` first. No line for `import.raw`, `formula.ms2`, `annot.level`, `screen.suspects`, `annot.regulatory`, `tp.review`, `spectra.ms2`, `spectra.lookup`, `quant.calibrate`, `quant.curve`, `qc.mass_accuracy`, `qc.run_order`, `report.methods`, `export.annotations`. The `cli-audit` skill looks in `cli.md`. `for-agents.md` plans use `features.detect@1`; the compact list has only version 2.

**Read first.** `docs/agenti/cli-passi.md`; `.claude/skills/cli-audit/SKILL.md`; `docs/agenti/for-agents.md`.

**Done means.** `cli-passi.md` and `cli-agenti.md` are at their 25,600 B cap: move text out first, then one line per step; a check in `tools/` lists steps without a line; the skill and the plans use the current versions. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Anything outside this finding.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
