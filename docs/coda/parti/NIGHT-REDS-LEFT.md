# NIGHT-REDS-LEFT: parts

The full prompts of the rows merged into `NIGHT-REDS-LEFT` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/NIGHT-REDS-LEFT.md`.

## NIGHT-SW-CACHE-FILL: the service worker cache is not filled in time in the night run

**Goal.** `e2e_sw_versione` and `e2e_motore_recupero` fail in the nightly full round (`notte.yml`, 9 Dec) and also alone on a full site: "the cache of <app> was not filled in time" with 755 of 872 files stored; missing: `static/browser.js` and the `static/esempi/*.mzML` files. Find why the fill stops or is slower than the wait (150 s in `wait_cache`), and fix the cause in the worker or the test state-wait, never by lengthening a pause blindly.

**Read first.** `mzlab/web/sw.js`, `tests_e2e/e2e_sw_versione.py` (`wait_cache`, `.fill-done`), `tests_e2e/e2e_motore_recupero.py`, `docs/agenti/test.md`, `.claude/skills/night-triage/SKILL.md`.

**Measure.** On a full site (`tools/prepara_sito.py`, recipe in the cloud notes: save `cp -a site /tmp/site-full`), run `python3 tools/verifica.py --site-ready --only e2e_sw_versione,e2e_motore_recupero` alone; log which files are missing and the worker messages over time. Say whether the fill stalls (worker stopped by the browser) or is only slow, and whether the fill order puts `browser.js` last.

**Done means.** Both tests green alone and in the nightly run; no wait loosened without a stated cause; a line in the PR body with the measured fill time.

**Out of scope.** Changing the cache layout.

**Follow-ups.** None.

## NIGHT-HEADER-SHIFT: the header and the first drawing move at start; the Flow tab must stay hidden

**Goal.** Four nightly reds share one family: `e2e_testata_stabile`, `e2e_primo_disegno`, `e2e_apertura_fluida` (shift of `#pbtools`, 0.0005) and `e2e_legende_dentro` (390 px touch, header wraps after the first drawing). Measured on 9 Dec at 400 px: `#nav` grows from 117 to 184 px at about 1.2 s because a third tab, Flow, appears (`#nav [data-late]{display:none!important}` in `app.css` until `tpmine-loader.js` turns it on). The owner's rule is that Flow is HIDDEN until they say otherwise: a fresh page showing the Flow tab, even late, is also a defect. First find why `window.MZLAB_FLOW` is true in a fresh browser context on the test site (the loader reads only `?flow=` or `localStorage mzlab.dev.flow`); make the default page never show the tab, and make the dev-on case (`?flow=1`) paint it from the first frame.

**Read first.** `mzlab/web/tpmine-loader.js` (flowOn, dropTabs, addTab), `mzlab/web/first-paint.js`, `mzlab/web/app.css` (line with `data-late`), `tests_e2e/e2e_testata_stabile.py`, `tests_e2e/lib.py` (`_extra`, `flow_hidden`), `tests_e2e/e2e_legende_dentro.py`.

**Measure.** Rerun `e2e_testata_stabile` at 400/800/1400 px, en-US and it-IT (the test still uses it-IT: mzLab is English only, drop it if it adds nothing), logging header height, `#nav` width and `#drop` top per frame; then `e2e_primo_disegno`, `e2e_apertura_fluida`, `e2e_legende_dentro` alone.

**Choices.** The startup-script cap (`tests/test_peso_avvio.py`) is almost full: any bytes added to startup scripts must be paid for in the same PR; never raise the cap.

**Done means.** The four tests green alone and in the night run; a fresh page has no Flow tab; no test loosened.

**Out of scope.** Turning Flow back on.

**Follow-ups.** None.
