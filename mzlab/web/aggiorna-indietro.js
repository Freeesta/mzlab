// @ts-strict
"use strict";
// Lazy (loadScript("aggiorna-indietro.js")) from aggiorna.js, desktop app only: the return to the web part shown before the last update
// (crates/mzlab-desktop/src/update_watch.rs). `state` reads the version to go back to and tells once an automatic return after an
// update that did not start; `back` is «Previous version» of the box after a check by hand (aggiorna.js). The failed version goes to qqq.upd.bad (skipped by the silent check).
const DESKBACK = (() => {
  const T = () => /** @type {any} */ (window).__TAURI__;
  const bad = (/** @type {string} */ v) => { try { localStorage.setItem(NOMI.KEY("upd.bad"), v); } catch (_) { /* optional */ } };
  const ask = async (/** @type {string} */ cmd) => JSON.parse(await T().core.invoke(cmd));
  const state = async (/** @type {Bag} */ c) => {
    let r = null; try { r = await ask("prev_state"); } catch (_) { return; }     // older binary: no command
    c.setPrev((r && r.prev) || "");
    const rb = r && r.rolled;
    if (rb && rb.reason !== "manual") { if (rb.from) bad(String(rb.from)); c.show(EH(I18N.t("update.rolled.failed")), [c.closeBtn()]); }
  };
  const back = async (/** @type {Bag} */ c) => {
    try {
      const r = await ask("prev_restore");
      if (r.status !== "ready") return;
      if (r.from) bad(String(r.from));
      c.setPrev(""); c.show(EH(I18N.t("update.back.ready")), [["restart", I18N.t("update.restart")], c.closeBtn()]);
    } catch (_) { c.show(EH(I18N.t("update.error.io")), [c.closeBtn()]); }
  };
  return { state, back };
})();
