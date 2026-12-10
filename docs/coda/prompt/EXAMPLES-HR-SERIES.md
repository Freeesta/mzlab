Read docs/coda/BRIEF.md.

# EXAMPLES-HR-SERIES: a cleaner HRMS series for the example

**Goal.** The HRMS example is the 0, 5, 10, 30 min points of the timolol TiO2 series (cropped to the RT window of the parent). On the full 13-point series the parent area is not monotonic: it is higher at 2 and 10 min than at 0, a loading variation (not a decay) until it vanishes between 20 and 30 min. The main product (loss of two hydrogens) does the clean bell: absent at 0, rising to a maximum at 20 min, gone at 30. So 0, 10, 20, 30 min tells the story better than 0, 5, 10, 30: the parent stays, the product peaks, then everything is gone. Test the claim with the engine (feature table on the 13 files, trend of the parent and the two main products), not by eye, and decide with the numbers.

**Needs owner decision (first).** Which points go public. The series is on Zenodo under CC-BY-4.0 (at least the 10 min raw: check which points are deposited; use the deposited files, with the citation in the README). A point not on Zenodo needs the owner's yes, listed per file with what becomes public (full scan and DDA MS2 centroids in the crop window).

**Read first.** `mzlab/web/shell.js` (`DEMO_SETS`), `mzlab/web/esempi/README.txt` (or `LEGGIMI.txt` if EXAMPLES-STORY-TEXT is not merged), `docs/agenti/INDICE.md` (grep `feature table`, `trend`), `docs/agenti/reference-library.md`.

**Do.**
- Pick the four points by the engine result; write the choice and the measured trend (relations, no values) in the PR body.
- Crop each to the same RT window the current examples use (find the crop tool or the recipe in `docs/agenti/` or `tools/`; if none, write it as `tools/crop_example.py` over the Rust reader through the CLI, deterministic, tested on a synthetic file). Keep centroids, keep MS2, indexed mzML.
- Replace the HRMS files in `mzlab/web/esempi/` and `DEMO_SETS.hrms`; update every test that names them (list the changed tests and fixtures in the PR body; the byte-exact ones are re-pinned and said so).
- Check the 3D map of the group opens and reads well (default settings), and that the DDA MS2 of the parent is present at every time.

**Done means.** HRMS chip shows a parent that disappears and a product that peaks; `pre_pr.py` green; e2e of the HR demo passes by name; sizes per file near the current ones (about 7 MB).

**Out of scope.** Other compounds; the Full Scan group.

**Follow-ups.** Closing step of the brief.
