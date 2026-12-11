Read docs/coda/BRIEF.md.

# TOLERANCE-SWEEP: a dev tool that alters library files and records how every reader copes

**Goal.** Owner's request (11 Dec 2026): mzLab must read what it can of files from new instruments and versions. The tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`) did this once by hand: it copied library files, changed a version number or wrote junk bytes at a few places, converted each copy and compared it with the clean file. Make it a tool, so every reader change can be checked against the same cases and silent changes are caught.

**Read first.** The study (case list and method), `tools/library.py` (fetch, cache), `tools/reader_coverage.py` (sweep and table, the model for this tool), `docs/agenti/reference-library.md`, `docs/agenti/reader-coverage.md`.

**Do.**
1. `tools/tolerance_sweep.py run [--only FAMILY] [--work DIR] [--json]`: fetch the study's library items, build the altered copies in the work folder (never in the repo; never alter the cached originals: the library checks SHA-256), run `mzlab-cli file convert --json` on each, and compare the mzML item by item with the clean file's (ignoring the `index` attribute, which shifts when an item is left out). Outcome per case: `refused` (exit, key), `partial` (read of declared, key), `silent` (items changed, exit 0, no warning: the bad outcome), `same`.
2. `tools/tolerance_sweep.py table --write` writes `docs/reader-tolerance.md` (generated; no value from the data: counts as "all", "all but N", percentages; library ids, not file names).
3. Cases: per family a version or type changed in the header, junk bytes at 2, 10, 50 and 97 % of the main data file, junk in each secondary file of a folder format, and for mzML an unknown element, an unknown compression term, a broken element and wrong index offsets. Synthetic files for the families the library lacks (Waters, ANDI).
4. Tests in `tests/` on synthetic files (no data repository): the tool's classification of each outcome. With the data repository the tool is a manual and nightly check, never a CI gate.

**Done means.** `python3 tools/tolerance_sweep.py run` reproduces the study's table; `docs/reader-tolerance.md` exists; the tests pass. `python3 tools/pre_pr.py` green.

**Out of scope.** Fixing what it finds (the study's other rows).

**Follow-ups.** Closing step of the brief.
