Read docs/coda/BRIEF.md.

# DOI-ORCID-FILL: put the DOI and the ORCID in the citation

**Goal.** After the Zenodo release gives the DOI, set `DOI` in `crates/mzlab-cli/src/citation.rs` (`cite.rs`) and `doi` / `orcid` in `CITATION.cff`. The owner chooses the ORCID to show.

**Read first.** `CITATION.cff`, `crates/mzlab-cli/src/citation.rs`.

**Done means.** The CLI citation text, the site citation and `CITATION.cff` carry the same DOI; a test compares them. `python3 tools/pre_pr.py` green.

**Out of scope.** Publishing the release.

**Follow-ups.** Closing step of the brief.
