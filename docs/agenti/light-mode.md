# Light mode (`mzlab/web/leggera.js`)

While Light mode is on, mzLab does no work the user did not ask for; everything still runs when the user asks for it. Owner decision of 6 Dec 2026 (permacomputing: "not doing", "care for hardware").

- **No setting**: Light mode follows fixed rules and has no option (removed 8 Dec 2026). An old `localStorage` `mzlab.light` value is deleted at load, silently. Same JS in the site and the desktop app; the engine is unchanged.
- **Rules**: on when the first of these holds, read in this order (`read()` in `leggera.js`); each is re-read when its signal changes.

  | Signal | `signal` | Source |
  |---|---|---|
  | browser asks to save data | `save-data` | `navigator.connection.saveData` |
  | battery low: not charging and under 25 % (the threshold `riscalda.js` uses) | `low-battery` | `navigator.getBattery()`, re-read on `chargingchange` and `levelchange` |
  | 2 GB of memory or less | `low-memory` | `navigator.deviceMemory` (Chrome, Edge) |
  | 2 cores or fewer | `few-cores` | `navigator.hardwareConcurrency` |

  Off (`battery`) on a battery with charge left and no other rule: battery alone is not a reason (owner decision of 9 Dec 2026). Off (`mains`) when the browser gives a signal and none holds; `none` (off) when it gives no battery or data-saving signal and no other rule holds (Safari, Firefox, the macOS app's WebKit). Memory and cores are only read when the browser reports them. Reduced motion is deliberately not a rule: it is an accessibility preference, not a measure of the machine, and with it the Flow bar and its late modules loaded on first use broke two header-walk tests.
- **Loading**: `leggera.js` is lazy (the start-up list has no room, `tests/test_peso_avvio.py`): `shell.js` loads it when the engine is ready and `riscalda.js` loads it and waits for `LEGGERA.known` (battery read) before its first request, so a warm-up never starts on battery by a race.
- **API**: `LEGGERA.on()`, `LEGGERA.state()` (`{on, signal}`), `LEGGERA.known`. A switch fires `mzlab-light` (`detail.on`, `detail.signal`).
- **Operation log**: every switch is a `light_mode` entry (`signal`, `state`; the entry carries `t`) through `WORKFLOW.logOp`, actor `auto` (`actor.md`). Not in `KNOWN_OPS`: nothing to re-apply.

## What it holds
- Warm-up of the pointed folder (`riscalda.js`, `data-folder.md`): no `api/warm` request; the queue is kept and offered again when Light mode turns off; `#cartinfo` shows `light.deferred` once, only when no other notice is there (`RISCALDA.held()`).
- Background fill of the service-worker cache (`sw.js`, `service-worker.md`): the page posts `{op: "sw-light", on}` at load and at each switch; the worker keeps it as `.light` in the `mzlab-opz` cache (next to `.nav-cache`; the cache goes when it holds neither), so a restarted worker remembers it. While on, the fill does not start and a running one stops after its current files; off resumes it at once. The fill of a waiting worker in `?nav=cache` mode (`install`) is not held: it is the update itself.
- Fetched ahead: OpenChemLib (`prefetchIdle`, `shell.js`), the Ketcher bundle after load (`first-paint.js`; the pointer on "Disegno" still warms it), the 3D viewer and the map's neighbouring scans (`mappa.js`), the map tables (`mappa-caldo.js`), the TP Mine package (`tpmine-loader.js`). Each loads on first use instead.
- Background download of a newer desktop app version (`aggiorna.js` `bgOn`, `rust-desktop-selfupdate.md`): the install click downloads it instead.
- Not held: anything the user started (a ticked sample of "Choose samples" is still copied ahead, `rust-prefetch.js`).
- CLI: never works in the background (`cli.md`), no flag.

## Tests
`tests_e2e/e2e_leggera.py` (signals faked: no warm-up request on a low battery, a battery with charge left stays off until its level falls, the folder hint, the log entry, resumed on mains; save-data, memory and cores each turn it on; no signal = off; no setting and a stored value dropped), `tests/test_riscalda.py` (held queue, resumed), `tests/sw_cache_node.mjs` (no fill while on, remembered by a restarted worker, resumed when off).
