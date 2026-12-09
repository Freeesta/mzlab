Read docs/coda/BRIEF.md.

# JOSS-PAPER-PREP: draft paper.md for the Journal of Open Source Software

**Goal.** `paper/paper.md` and `paper/paper.bib` (new) in JOSS format: summary, statement of need, state of the field (ProteoWizard, MZmine, Skyline, MS-DIAL, OpenMassSpec, cited), design (one Rust engine for site, app and CLI with byte-identical parity, CLI for AI agents), research use (citations and users at that date, from the owner), AI usage disclosure (tools, versions, how the owner reviewed and decided), acknowledgements. Plus `paper/CHECKLIST.md`: each JOSS review criterion with the file that meets it or "missing".

**Why.** Strategy study of 9 Dec 2026 (owner): JOSS is free and indexed; it accepts repositories public for at least 6 months (mzLab: from 6 Apr 2027) with evidence of real research use, and since 2026 looks closely at AI-assisted projects, so the disclosure and the human design choices must be explicit.

**Read first.** https://joss.readthedocs.io/en/latest/submitting.html and the review criteria page, `docs/studies/PUBLICATION_ROADMAP.md`, `README.md`, `CITATION.cff`, `THIRD-PARTY-LICENSES.md`, `CONTRIBUTING.md`.

**Scope.**
- 750-1,750 words as JOSS asks; English; the owner is the only author unless the owner says otherwise.
- The JOSS paper-draft GitHub Action (`openjournals/openjournals-draft-action`) builds the PDF in CI on changes under `paper/` only.
- No value from real lab data.

**Done means.** 1. The draft PDF builds in CI. 2. The checklist names every missing item (for example community guidelines, external contributors). 3. `python3 tools/pre_pr.py` green.

**Out of scope.** Submitting (the owner does it).

**Follow-ups.** Closing step of the brief; one row per missing checklist item.
