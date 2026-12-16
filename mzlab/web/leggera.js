// @ts-strict
"use strict";
// Light mode (docs/agenti/light-mode.md): while it is on, mzLab does no work the user did not ask for: no warm-up of the pointed folder (riscalda.js), no background
// fill of the service-worker cache (sw.js), no modules or map tiles fetched ahead. Everything still runs when the user asks for it. There is no setting: it follows
// fixed rules (phone workspace, low battery, data saving, 2 GB of memory or less, 2 cores or fewer); a browser with none of these signals keeps it off.
// Each switch goes to the operation log (state, signal; the entry carries the time). Classic script loaded by shell.js once the engine is ready (and by riscalda.js),
// the same file in the site and the desktop app.
(() => {
  const nav = /** @type {any} */ (navigator);
  /** @type {any} */ let battery = null;
  let on = false, signal = "none", ready = false;
  /** @type {Array<[string, Record<string, any>, string]>} */ const pend = [];
  // the old preference (Auto / On / Off) is gone: a stored value is dropped without a word
  try { localStorage.removeItem(typeof NOMI !== "undefined" ? NOMI.KEY("light") : "mzlab.light"); } catch (_) { /* storage blocked */ }
  /** the first rule that holds, in the order of the table in light-mode.md; "battery" (off) on a battery with charge left, "mains" when the browser gives signals and none holds, "none" when it gives no signal at all */
  function read() {
    if (document.documentElement.classList.contains("phone-device")) return "phone";
    const c = nav.connection;
    if (c && c.saveData) return "save-data";
    const away = battery && !battery.charging;
    if (away && battery.level < 0.25) return "low-battery";      // owner decision of 9 Dec 2026: battery alone is not a reason; the threshold riscalda.js uses
    if (nav.deviceMemory && nav.deviceMemory <= 2) return "low-memory";
    if (nav.hardwareConcurrency && nav.hardwareConcurrency <= 2) return "few-cores";
    return away ? "battery" : nav.getBattery || c ? "mains" : "none";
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
    const s = read(), next = s !== "mains" && s !== "none" && s !== "battery";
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
      if (nav.getBattery) { battery = await nav.getBattery.call(navigator); for (const ev of ["chargingchange", "levelchange"]) battery.addEventListener(ev, update); update(); }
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
