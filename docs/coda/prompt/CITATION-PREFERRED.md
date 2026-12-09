Read docs/coda/BRIEF.md.

# CITATION-PREFERRED: point citations to the paper once it exists

**Goal.** When the preprint (planned on ChemRxiv, 15 Jan 2027) has a DOI, `CITATION.cff` gets a `preferred-citation` for it, and the citation text of site, app and CLI prints the paper first and the software DOI second.

**Why.** Citations accrue mostly to articles; GitHub's "Cite this repository" and most tools read `preferred-citation`.

**Read first.** `CITATION.cff`, `.zenodo.json` (add the paper as `related_identifiers`, relation `isDescribedBy`), `crates/mzlab-core/src/cite.rs`, `crates/mzlab-cli/src/citation.rs`, `tests/test_citazione.py`, `docs/zenodo.md`, README "How to cite".

**Scope.**
- `preferred-citation` (type `article`, authors as on the preprint, DOI, year); later swapped to the journal article.
- One constant for the paper reference in `cite.rs`, rendered the same in the three places; parity test.
- README and `--help` citation lines.

**Done means.** GitHub shows the paper in "Cite this repository" (check the rendered file with `cffconvert` or the CFF schema in a test); parity test green; `python3 tools/pre_pr.py` green.

**Out of scope.** Writing the paper.

**Follow-ups.** Closing step of the brief.
