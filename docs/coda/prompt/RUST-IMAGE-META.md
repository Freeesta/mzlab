Read docs/coda/BRIEF.md.

# RUST-IMAGE-META: the how-to-cite metadata in engine-written SVGs

**Goal.** PR 4205 puts the citation metadata in the images the page writes. Put the same metadata (title, creator "mzLab", DOI) in the SVGs the Rust engine writes (figures from the CLI and the engine routes), same bytes in site, app and CLI.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A parity test on one figure per writer; no change to the drawn content. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
