Read docs/coda/BRIEF.md.

# NIGHT-SW-CACHE-FILL: the service worker cache is not filled in time in the night run

**Goal.** `e2e_sw_versione` and `e2e_motore_recupero` fail in the nightly full round (`notte.yml`, 9 Dec) and also alone on a full site: "the cache of <app> was not filled in time" with 755 of 872 files stored; missing: `static/browser.js` and the `static/esempi/*.mzML` files. Find why the fill stops or is slower than the wait (150 s in `wait_cache`), and fix the cause in the worker or the test state-wait, never by lengthening a pause blindly.

**Read first.** `mzlab/web/sw.js`, `tests_e2e/e2e_sw_versione.py` (`wait_cache`, `.fill-done`), `tests_e2e/e2e_motore_recupero.py`, `docs/agenti/test.md`, `.claude/skills/night-triage/SKILL.md`.

**Measure.** On a full site (`tools/prepara_sito.py`, recipe in the cloud notes: save `cp -a site /tmp/site-full`), run `python3 tools/verifica.py --site-ready --only e2e_sw_versione,e2e_motore_recupero` alone; log which files are missing and the worker messages over time. Say whether the fill stalls (worker stopped by the browser) or is only slow, and whether the fill order puts `browser.js` last.

**Done means.** Both tests green alone and in the nightly run; no wait loosened without a stated cause; a line in the PR body with the measured fill time.

**Out of scope.** Changing the cache layout.

**Follow-ups.** None.
