Read docs/coda/BRIEF.md.

# TUTORIAL-PUBLIC-DATA: a step-by-step tutorial on a public QTRAP dataset

**Goal.** `docs/users/tutorial-mrm.md` (new): open a public SCIEX QTRAP MRM dataset in the site, integrate one compound across the files, build the calibration, export the table and the report, cite mzLab. 10-15 steps, one screenshot per key step (taken with Playwright from synthetic files of the same shape if the public files cannot be fetched from the cloud), expected time 15 minutes. A second, shorter section does the same from the CLI with `--json`, for agents.

**Why.** Strategy study of 9 Dec 2026 (owner): tutorials on public data are what other labs try first and what reviewers (JOSS, journals) ask for; the same page is the script of a 3-minute video the owner will record.

**Read first.** `docs/users/students.md`, `docs/users/README.md`, `docs/coda/prompt/WIFF-PUBLIC-SET.md` (manifest of public `.wiff`), `docs/agenti/for-agents.md`, `docs/agenti/cli-agenti.md`.

**Scope.**
- The dataset is named by its public accession (MetaboLights, MassIVE or PRIDE) from the WIFF-PUBLIC-SET manifest; if that row is not merged, use the synthetic example files and say the public dataset comes later.
- A `video-script` section: what to show in 3 minutes, in order, one line each.
- Linked from README and the site help (new `lang/` key).
- No lab data, no value from `mzlab-dati`.

**Done means.** 1. Every CLI command in the page runs in a test on synthetic data (pattern of the existing CLI doc tests). 2. Screenshots under 300 KB each. 3. `python3 tools/pre_pr.py` green.

**Out of scope.** Recording the video; HR tutorial (a follow-up row).

**Follow-ups.** Closing step of the brief; add a row for the HR non-targeted tutorial.
