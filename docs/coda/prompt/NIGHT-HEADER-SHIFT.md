Read docs/coda/BRIEF.md.

# NIGHT-HEADER-SHIFT: the header and the first drawing move at start; the Flow tab must stay hidden

**Goal.** Four nightly reds share one family: `e2e_testata_stabile`, `e2e_primo_disegno`, `e2e_apertura_fluida` (shift of `#pbtools`, 0.0005) and `e2e_legende_dentro` (390 px touch, header wraps after the first drawing). Measured on 9 Dec at 400 px: `#nav` grows from 117 to 184 px at about 1.2 s because a third tab, Flow, appears (`#nav [data-late]{display:none!important}` in `app.css` until `tpmine-loader.js` turns it on). The owner's rule is that Flow is HIDDEN until they say otherwise: a fresh page showing the Flow tab, even late, is also a defect. First find why `window.MZLAB_FLOW` is true in a fresh browser context on the test site (the loader reads only `?flow=` or `localStorage mzlab.dev.flow`); make the default page never show the tab, and make the dev-on case (`?flow=1`) paint it from the first frame.

**Read first.** `mzlab/web/tpmine-loader.js` (flowOn, dropTabs, addTab), `mzlab/web/first-paint.js`, `mzlab/web/app.css` (line with `data-late`), `tests_e2e/e2e_testata_stabile.py`, `tests_e2e/lib.py` (`_extra`, `flow_hidden`), `tests_e2e/e2e_legende_dentro.py`.

**Measure.** Rerun `e2e_testata_stabile` at 400/800/1400 px, en-US and it-IT (the test still uses it-IT: mzLab is English only, drop it if it adds nothing), logging header height, `#nav` width and `#drop` top per frame; then `e2e_primo_disegno`, `e2e_apertura_fluida`, `e2e_legende_dentro` alone.

**Choices.** The startup-script cap (`tests/test_peso_avvio.py`) is almost full: any bytes added to startup scripts must be paid for in the same PR; never raise the cap.

**Done means.** The four tests green alone and in the night run; a fresh page has no Flow tab; no test loosened.

**Out of scope.** Turning Flow back on.

**Follow-ups.** None.
