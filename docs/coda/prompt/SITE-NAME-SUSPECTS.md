Read docs/coda/BRIEF.md.

# SITE-NAME-SUSPECTS: two suspected file-name bugs of the site

**Goal.** Suspected, not run: `tipo-file.js` keeps a manual experiment type keyed by file name that survives the Files reset; `drop-unico.js` does not rename a dropped loose file with the same name and a different size. Reproduce each; fix what is real. From the site bug hunt of 7 December 2026 (re-checked on main on 9 December: still present).

**Read first.** `mzlab/web/tipo-file.js`, `mzlab/web/drop-unico.js`.

**Done means.** an e2e per real bug; or the row closed with the evidence. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
