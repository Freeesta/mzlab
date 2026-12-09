Read docs/coda/BRIEF.md.

# BP4NTA-REPORT: BP4NTA reporting sheet and PFAS confidence scale

**Goal.** Export a non-targeted screening run as the BP4NTA study reporting tool (the fields its checklist asks: sample prep, acquisition, processing parameters, QA/QC, identification levels) filled from the run record, and add the PFAS confidence scale (Charbonnet et al. 2022) beside the Schymanski levels for PFAS rows. Journals ask for both. Check the current BP4NTA field list and the PFAS scale on the web and cite them in the PR. One of the ten proposals of the external HRMS audit (A) of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`); owner's yes of 9 December 2026.

**Read first.** `docs/agenti/levels.md`, `docs/agenti/high-resolution-statistics.md` (`table pfas`), the run record area file named by `docs/agenti/INDICE.md` (grep `record`).

**Done means.** an export step and CLI route; every field either filled from the record or listed as missing; PFAS level with its reason per row; parity; a synthetic run as test. `python3 tools/pre_pr.py` green.

**Out of scope.** Changing the Schymanski levels.

**Follow-ups.** Closing step of the brief.
