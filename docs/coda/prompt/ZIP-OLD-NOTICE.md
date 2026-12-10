Read docs/coda/BRIEF.md.

# ZIP-OLD-NOTICE

**Goal.** `mzlab/web/shell.js` still builds the notice `unopen.zip` ("is a .zip archive and mzLab cannot open it yet") from before ZIP-OPEN. Check whether any path still fills `rep.zip` now that `zipToFiles` (`mzlab/web/zip-open.js`) expands every .zip; if none does, remove the branch in `shell.js` and the key `unopen.zip` from `mzlab/web/lang/en/more-press-xic.js`. If a path still uses it, reword the text so it does not say mzLab cannot open a .zip.

**Read first.** `mzlab/web/shell.js`, `mzlab/web/zip-open.js`.

**Done means.** No text of the site says a .zip cannot be opened; `python3 tools/controlla_i18n.py` and `tests_e2e/e2e_converti.py` are green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** None known; note any in the PR's Queue section.
