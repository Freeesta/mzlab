Read docs/coda/BRIEF.md.

# FT-LOBE-LOG

**Goal.** The align log names how many rows were dropped as side lobes, per file (`drop_artefacts`, `align.rs` `Cursor::next`), in `flow run` stderr and the step result, same text in site, app and CLI; plus an end-to-end test with a synthetic TOF-like mzML (analyzer TOFMS) that keeps a weak co-eluter 100 ppm from a 100 times taller peak, and an FTMS twin that marks it.

**Read first.** `align.rs` (`Cursor::next`), `drop_artefacts`.

**Done means.** The log line and the two end-to-end tests exist with byte parity.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
