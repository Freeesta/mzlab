// @ts-strict
"use strict";
// Light mode (docs/agenti/light-mode.md): while it is on, mzLab does no work the user did not ask for: no warm-up of the pointed folder (riscalda.js), no background
// fill of the service-worker cache (sw.js), no modules or map tiles fetched ahead. Everything still runs when the user asks for it. There is no setting: it follows
// fixed rules (battery, data saving, reduced motion, 2 GB of memory or less, 2 cores or fewer); a browser with none of these signals keeps it off.
// Each switch goes to the operation log (state, signal; the entry carries the time). Classic script loaded by shell.js once the engine is ready (and by riscalda.js),
// the same file in the site and the desktop app.
(() => {
  const nav = /** @type {any} */ (navigator);
  /** @type {any} */ let battery = null;
  let on = false, signal = "none", ready = false;
  /** @type {Array<[string, Record<string, any>, string]>} */ const pend = [];
  // the old preference (Auto / On / Off) is gone: a stored value is dropped without a word
  try { localStorage.removeItem(typeof NOMI !== "undefined" ? NOMI.KEY("light") : "mzlab.light"); } catch (_) { /* storage blocked */ }
  const motion = () => { try { return matchMedia("(prefers-reduced-motion: reduce)").matches; } catch (_) { return false; } };
  /** the first rule that holds, in the order of the table in light-mode.md; "mains" when the browser gives signals and none holds, "none" when it gives no signal at all */
  function read() {
    const c = nav.connection;
    if (c && c.saveData) return "save-data";
    if (battery && !battery.charging) return "battery";
    if (motion()) return "reduced-motion";
    if (nav.deviceMemory && nav.deviceMemory <= 2) return "low-memory";
    if (nav.hardwareConcurrency && nav.hardwareConcurrency <= 2) return "few-cores";
    return nav.getBattery || c ? "mains" : "none";
  }
  function flush() {
    const W = /** @type {any} */ (window).WORKFLOW;
    if (!W || !W.logOp) { if (pend.length) setTimeout(flush, 1000); return; }
    for (const [op, d, actor] of pend.splice(0)) W.logOp(op, d, actor);
  }
  /** tells the service worker (site only): it stops or resumes its background fill */
  function tellSw() {
    try { if (nav.serviceWorker) nav.serviceWorker.ready.then((/** @type {ServiceWorkerRegistration} */ r) => { if (r.active) r.active.postMessage({ op: "sw-light", on }); }).catch(() => {}); } catch (_) { /* no worker */ }
  }
  function update() {
    const s = read(), next = s !== "mains" && s !== "none";
    signal = s;
    const flip = next !== on;
    on = next;
    if (flip) { pend.push(["light_mode", { signal, state: on ? "on" : "off" }, "auto"]); flush(); }
    if (ready) { tellSw(); if (flip) dispatchEvent(new CustomEvent("mzlab-light", { detail: { on, signal } })); }
  }
  update();
  ready = true;
  /** resolves once the battery is read (or at once without the API): background work waits for it, so it never starts on battery by a race */
  const known = (async () => {
    try {
      const c = nav.connection;
      if (c && c.addEventListener) c.addEventListener("change", update);
      try { matchMedia("(prefers-reduced-motion: reduce)").addEventListener("change", update); } catch (_) { /* no media query events */ }
      if (nav.getBattery) { battery = await nav.getBattery.call(navigator); battery.addEventListener("chargingchange", update); update(); }
    } catch (_) { /* no signal: stays off */ }
    tellSw();
  })();

  /** @type {any} */ (window).LEGGERA = {
    /** true while background work must not start */
    on: () => on,
    known,
    state: () => ({ on, signal }),
  };
})();
