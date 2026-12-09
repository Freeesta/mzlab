Read docs/coda/BRIEF.md.

# VALIDATION-STATUS: one page that says what is validated and what is not

**Goal.** `docs/users/validation.md` (new): a short table, readable by a chemist, of what has an independent check today and what does not: file readers (from `docs/reader-coverage.md`: read, partly read, refused, how many with an independent reference), MRM integration and calibration (compared with what, on which data), feature detection, library search, in silico. Each row: function, how it was checked, on how many public files, status (checked / partly / not yet), link to the evidence. Plus one paragraph "until a row is checked, confirm numbers that go into a thesis or paper with your instrument software", written once, here only.

**Why.** Strategy study of 9 Dec 2026 (owner): colleagues will start using the app before the validation of the paper is finished. A page of facts protects users and the project better than warnings on results, which CLAUDE.md forbids.

**Read first.** `docs/reader-coverage.md`, `docs/agenti/reader-coverage.md`, `docs/agenti/mzfinder-validation.md`, `docs/studies/PUBLICATION_ROADMAP.md`, `docs/users/students.md`, `README.md`.

**Scope.**
- Numbers come from the generated coverage files, never typed by hand: if a number is needed, a small `tools/` step reads it, or the page links the generated table.
- README and the site help link the page in one line (new `lang/` key).
- No value from real lab data; public-file counts only.

**Done means.** 1. Every row links to its evidence file or says "not yet". 2. A test fails if the page names a status the coverage table contradicts, or the page only links the table (choose the simpler and say why in the PR). 3. `python3 tools/pre_pr.py` green.

**Out of scope.** Running new validations (rows WIFF-PWIZ-REPORT, QUANT-COMPARE).

**Follow-ups.** Closing step of the brief; when QUANT-COMPARE merges, its PR updates the quantification row.
