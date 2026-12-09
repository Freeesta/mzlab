Read docs/coda/BRIEF.md.

# NAV-CACHE-DEFAULT: Serve the page from the cache by default

**Goal.** `sw.js` already serves the page itself from its cache when a visitor has opened the site once with `?nav=cache`; the default is network first. Make the cached page the default (owner decision): a returning visitor then waits for no network answer before the first paint, and an offline visit opens at once instead of after the 3 s wait.

**Needs the owner.** The price is visible: a new version of the site shows one load later, after the "New version ready" line with "Reload" (`sw-avviso.js`). Do not start before the owner says yes.

**Read first.** `docs/agenti/service-worker.md` (the `?nav=cache` paragraph), `docs/agenti/measurements-navigation.md`, `docs/agenti/site-speed-roadmap.md` (lever 2), `mzlab/web/sw.js`, `tests/sw_cache_node.mjs`, `tests_e2e/e2e_sw_versione.py`.

**Done means.** (1) With no switch stored the worker behaves as `?nav=cache` does now; `?nav=network` still turns it off and is remembered; "Start from scratch" goes back to the default. (2) The first install and an incomplete cache stay network first. (3) `sw_cache_node.mjs` and `e2e_sw_versione.py` cover the default (old version, then the notice, then the new version after "Reload"; never files of two versions). (4) `tests_e2e/misura_avvio_sw.py --variants` before/after in `measurements-navigation.md`. (5) The engine start recovery of `service-worker.md` still gets a fresh page.

**Out of scope.** The desktop app (no service worker). Any change to what is cached.

**Follow-ups.** Closing step of the brief.
