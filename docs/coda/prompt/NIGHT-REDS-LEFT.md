Read docs/coda/BRIEF.md.

# NIGHT-REDS-LEFT: the night-only e2e reds still open

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/NIGHT-REDS-LEFT.md`; read it first.

1. **NIGHT-SW-CACHE-FILL**: `e2e_sw_versione` and `e2e_motore_recupero` fail in the nightly full round (`notte.yml`, 9 Dec) and also alone on a full site: "the cache of <app> was not filled in time" with 755 of 872 files stored; missing: `static/browser.js` and the `static/esempi/*.mzML` files. Find why the fill stops or is slower than the wait (150 s in `wait_cache`), and fix the cause in the worker or the test state-wait, never by lengthening a pause blindly.
2. **NIGHT-HEADER-SHIFT**: Four nightly reds share one family: `e2e_testata_stabile`, `e2e_primo_disegno`, `e2e_apertura_fluida` (shift of `#pbtools`, 0.0005) and `e2e_legende_dentro` (390 px touch, header wraps after the first drawing). Measured on 9 Dec at 400 px: `#nav` grows from 117 to 184 px at about 1.2 s because a third tab, Flow, appears (`#nav [data-late]{display:none!important}` in `app.css` until `tpmine-loader.js` turns it on). The owner's rule is that Flow is HIDDEN until they say otherwise: a fresh page showing the Flow tab, even late, is also a defect. First find why `window.MZLAB_FLOW` is true in a fresh browser context on the test site (the loader reads only `?flow=` or `localStorage mzlab.dev.flow`); make the default page never show the tab, and make the dev-on case (`?flow=1`) paint it from the first frame.

**Read first.** `docs/coda/parti/NIGHT-REDS-LEFT.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: NIGHT-REDS-LEFT`.
