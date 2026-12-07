# Light mode (`mzlab/web/leggera.js`)

While Light mode is on, mzLab does no work the user did not ask for; everything still runs when the user asks for it. Owner decision of 6 Dec 2026 (permacomputing: "not doing", "care for hardware").

- **Preference**: settings gear, "Light mode" (Auto, On, Off), the `IMPCOMP` radiogroup `uip-light` with one `role=status` line (`#uip-light-st`). Stored in `localStorage` `mzlab.light` (`on` / `off`; no key = Auto). Same JS and key in the site and the desktop app; the engine is unchanged.
- **Auto**: on while `navigator.connection.saveData` is true, or `navigator.getBattery()` says not charging with level < 25 % (`low-battery`, the threshold `riscalda.js` uses); off otherwise, also on plain battery (`battery`, level fine). Owner decision of 7 Dec 2026: battery alone is not a reason. No browser API reports the OS power-saver mode, so none is claimed; `saveData` is the nearest standard signal. A browser with neither signal (Safari, Firefox, the macOS app's WebKit) keeps Auto off and the status line says why (`light.nosignal`). On always works.
- **Loading**: `leggera.js` is lazy (the start-up list has no room, `tests/test_peso_avvio.py`): `shell.js` loads it when the engine is ready and `riscalda.js` loads it and waits for `LEGGERA.known` (battery read) before its first request, so a warm-up never starts on battery by a race.
- **API**: `LEGGERA.on()`, `LEGGERA.state()` (`{on, mode, signal}`; `signal` is `low-battery`, `battery`, `save-data`, `mains`, `none`, or the forced `on` / `off`), `LEGGERA.known`, `row()` / `bind()` for the settings. A switch fires `mzlab-light` (`detail.on`, `detail.signal`).
- **Operation log**: every switch is a `light_mode` entry (`mode`, `signal`, `state`; the entry carries `t`) through `WORKFLOW.logOp`, actor `auto` for a signal, `user` for the preference (`actor.md`). Not in `KNOWN_OPS`: nothing to re-apply.

## What it holds
- Warm-up of the pointed folder (`riscalda.js`, `data-folder.md`): no `api/warm` request; the queue is kept and offered again when Light mode turns off; `#cartinfo` shows `light.deferred` once, only when no other notice is there (`RISCALDA.held()`).
- Background fill of the service-worker cache (`sw.js`, `service-worker.md`): the page posts `{op: "sw-light", on}` at load and at each switch; the worker keeps it as `.light` in the `mzlab-opz` cache (next to `.nav-cache`; the cache goes when it holds neither), so a restarted worker remembers it. While on, the fill does not start and a running one stops after its current files; off resumes it at once. The fill of a waiting worker in `?nav=cache` mode (`install`) is not held: it is the update itself.
- Fetched ahead: OpenChemLib (`prefetchIdle`, `shell.js`), the Ketcher bundle after load (`first-paint.js`; the pointer on "Disegno" still warms it), the 3D viewer and the map's neighbouring scans (`mappa.js`), the map tables (`mappa-caldo.js`), the TP Mine package (`tpmine-loader.js`). Each loads on first use instead.
- Not held: anything the user started (a ticked sample of "Choose samples" is still copied ahead, `rust-prefetch.js`).
- CLI: never works in the background (`cli.md`), no flag.

## Tests
`tests_e2e/e2e_leggera.py` (battery and save-data faked: no warm-up request on battery, the hint, the log entry, resumed on mains; On and Off override Auto; no signal = off with the reason; keyboard, axe, 390 px), `tests/test_riscalda.py` (held queue, resumed), `tests/sw_cache_node.mjs` (no fill while on, remembered by a restarted worker, resumed when off).
