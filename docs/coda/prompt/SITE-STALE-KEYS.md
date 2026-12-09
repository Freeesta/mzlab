Read docs/coda/BRIEF.md.

# SITE-STALE-KEYS: two stale keys in the site's storage code

**Goal.** `pulizia.js` reads `io.annota` while `rust-worker.js` passes `annotate` (dead in production; its test passes with the wrong key). `esporta-dati.js` excludes runtime keys by old Italian names (`avvii`, `migrato`, `sessione`) that are now English. Align both with the current names and make the tests use the real ones. From the site bug hunt of 7 December 2026 (re-checked on main on 9 December: still present).

**Read first.** `mzlab/web/pulizia.js`, `mzlab/web/rust-worker.js`, `mzlab/web/esporta-dati.js`, their tests (grep the names).

**Done means.** tests use the names the worker and the page write; no Italian key names left there. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
