Read docs/coda/BRIEF.md.

# DOI-ORCID-FILL: put the DOI and ORCID where the citation is built

**Goal.** PR 4205 adds a how-to-cite line. Set `DOI` in `crates/mzlab-cli/src/citation.rs` and `doi`/`orcid` in `CITATION.cff` (concept DOI 10.5281/zenodo.24946752) so every place that cites mzLab prints them.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** One test that the CLI text, the About box and `CITATION.cff` carry the same DOI; no other place hard-codes it. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
