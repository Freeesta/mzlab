// @ts-strict
"use strict";
// Light mode (docs/agenti/light-mode.md): while it is on, mzLab does no work the user did not ask for: no warm-up of the pointed folder (riscalda.js), no background
// fill of the service-worker cache (sw.js), no modules or map tiles fetched ahead. Everything still runs when the user asks for it. Preference «auto» | «on» | «off»;
// Auto is on when the browser asks to save data (saveData) or the battery is low and not charging (getBattery, level < 25 %, the threshold riscalda.js uses); plain battery use does not turn it on. Neither signal (Safari, Firefox, WebKit) means off.
// Each switch goes to the operation log (state, signal; the entry carries the time). Classic script loaded by shell.js once the engine is ready (and by riscalda.js),
// the same file in the site and the desktop app.
(() => {
  const KEY = typeof NOMI !== "undefined" ? NOMI.KEY("light") : "mzlab.light";
  const T = (/** @type {string} */ k, /** @type {Record<string, any>} */ p = {}) => (typeof I18N !== "undefined" ? I18N.t(k, p) : k);
  const nav = /** @type {any} */ (navigator);
  /** @type {any} */ let battery = null;
  let on = false, signal = "none", ready = false;
  /** @type {Array<[string, Record<string, any>, string]>} */ const pend = [];
  const mode = () => { try { const v = localStorage.getItem(KEY); return v === "on" || v === "off" ? v : "auto"; } catch (_) { return "auto"; } };
  /** the browser gives at least one of the two signals */
  const signals = () => !!(nav.getBattery || (nav.connection && "saveData" in nav.connection));
  /** what Auto reads now: "save-data", "low-battery", "battery" (discharging, level fine), "mains" or "none" (no signal in this browser) */
  function read() {
    const c = nav.connection;
    if (c && c.saveData) return "save-data";
    if (battery) return battery.charging ? "mains" : battery.level < 0.25 ? "low-battery" : "battery";
    return signals() ? "mains" : "none";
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
  /** @param {string} actor "auto" for a signal, "user" for the preference */
  function update(actor) {
    const m = mode(), s = read(), next = m === "on" || (m === "auto" && (s === "low-battery" || s === "save-data"));
    signal = m === "auto" ? s : m;
    const changed = next !== on;
    on = next;
    if (changed || actor === "user") { pend.push(["light_mode", { mode: m, signal, state: on ? "on" : "off" }, m === "auto" ? actor : "user"]); flush(); }
    if (ready) { tellSw(); if (changed) dispatchEvent(new CustomEvent("mzlab-light", { detail: { on, signal } })); }
    paint();
  }
  function paint() {
    const h = document.getElementById("uip-light-st");
    if (h) h.textContent = hint();
  }
  /** @type {Record<string, string>} */ const WHY = { battery: "light.why.battery", "low-battery": "light.why.lowbattery", "save-data": "light.why.savedata", mains: "light.why.mains", on: "light.why.on", off: "light.why.off" };
  const hint = () => T(signal === "none" ? "light.nosignal" : on ? "light.now.on" : "light.now.off", { why: T(WHY[signal] || "light.why.on") });
  update("auto");
  ready = true;
  /** resolves once the battery is read (or at once without the API): background work waits for it, so it never starts on battery by a race */
  const known = (async () => {
    try {
      const c = nav.connection;
      if (c && c.addEventListener) c.addEventListener("change", () => update("auto"));
      if (nav.getBattery) { battery = await nav.getBattery.call(navigator); for (const ev of ["chargingchange", "levelchange"]) battery.addEventListener(ev, () => update("auto")); update("auto"); }
    } catch (_) { /* no signal: Auto stays off */ }
    tellSw();
  })();

  /** @type {any} */ (window).LEGGERA = {
    /** true while background work must not start */
    on: () => on,
    known,
    state: () => ({ on, mode: mode(), signal }),
    /** the settings row (settings.js): three options and one status line */
    row() {
      const C = /** @type {any} */ (window).IMPCOMP, m = mode();
      const radios = C.radios("uip-light", [["auto", T("light.auto"), T("light.auto.tip")], ["on", T("light.on"), T("light.on.tip")], ["off", T("light.off"), T("light.off.tip")]], m, "seg");
      return C.section(T("light.label"), C.opts("seg3", radios, T("light.tip"), "uip-light-l"), "uip-light-l") + `<div class="hint" id="uip-light-st" role="status" aria-live="polite">${C.esc(hint())}</div>`;
    },
    bind(/** @type {HTMLElement} */ d) {
      d.querySelectorAll('input[name="uip-light"]').forEach(r => r.addEventListener("change", e => {
        const t = /** @type {HTMLInputElement} */ (e.target); if (!t.checked) return;
        try { if (t.value === "auto") localStorage.removeItem(KEY); else localStorage.setItem(KEY, t.value); } catch (_) { /* storage blocked: Auto */ }
        update("user");
      }));
    },
  };
})();
