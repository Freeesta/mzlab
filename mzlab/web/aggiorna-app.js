// @ts-strict
"use strict";
// Lazy (loadScript("aggiorna-app.js")) from aggiorna.js: the notice of a newer release of the desktop app. Where the binary can update itself
// (Tauri updater, our own key; crates/mzlab-desktop/src/selfupdate_app.rs) it has «Install and restart»; otherwise (.deb, a build without the
// key, an older binary) only the download link (command release_check, GitHub's public releases API). Closed for a version = qqq.rel.seen.
const DESKUPDAPP = (() => {
  /** @param {Bag} c @param {boolean} force */
  async function release(c, force) {
    const s = await c.call("selfupdate_check", { silent: !force });
    if (s && s.rolled) c.corner("rolledbox", I18N.t("selfupdate.rolled", { version: s.rolled.version, back: s.rolled.back_to }), c.REL_LATEST, "rolled.seen", s.rolled.version);
    if (s && s.status === "newer" && s.version) {
      // a manual check shows it even when closed before: otherwise a closed version could never be installed
      if (!force && s.version === c.seenOf("rel")) return;
      const d = /** @type {HTMLElement} */ (c.corner("relbox", I18N.t("release.new", { version: s.version }), c.REL_LATEST, "rel.seen", s.version));
      const msg = /** @type {HTMLElement} */ (d.firstChild), bar = /** @type {HTMLElement} */ (d.lastChild);
      const go = document.createElement("button"); go.type = "button"; go.textContent = I18N.t("selfupdate.install");
      go.onclick = () => install(c, msg, go);
      bar.prepend(go);
      if (c.bgOn()) background(c, msg, go, bar);
      return;
    }
    if (s && (s.status === "none" || s.status === "skipped")) return;
    const r = await c.call("release_check");
    if (!r || r.status !== "newer" || !r.version || r.version === c.seenOf("rel")) return;
    c.corner("relbox", I18N.t("release.new", { version: r.version }), c.REL_LATEST, "rel.seen", r.version);
  }
  // Background download (switch on by default): a real bar while it runs, then «Ready to install»; the click only installs. Closing the box
  // keeps the download; failing keeps today's behaviour (the click downloads).
  /** @param {Bag} c @param {HTMLElement} msg @param {HTMLButtonElement} go @param {HTMLElement} bar */
  async function background(c, msg, go, bar) {
    go.disabled = true; const orig = msg.textContent;
    const p = document.createElement("progress"); p.max = 100; p.setAttribute("aria-label", I18N.t("selfupdate.bg"));
    p.style.cssText = "width:100%;display:block;margin-top:6px"; msg.after(p);
    msg.textContent = I18N.t("selfupdate.bg");
    const ev = c.T().event;
    const un = ev ? await ev.listen("selfupdate-progress", (/** @type {Bag} */ e) => {
      const { bytes = 0, total = 0 } = e.payload || {};
      if (total) p.value = Math.min(100, 100 * bytes / total);
      else p.removeAttribute("value");
      msg.textContent = I18N.t("selfupdate.bg.size", { size: c.mb(bytes) });
    }) : null;
    const r = await c.call("selfupdate_prefetch");
    if (un) un();
    p.remove();
    if (r && r.status === "ready" && msg.isConnected) { msg.textContent = I18N.t("selfupdate.ready", { version: r.version }); go.disabled = false; }
    else if (msg.isConnected) { msg.textContent = orig; go.disabled = false; }
  }
  // Download (progress), check of the signature, copy of this version, install; the app closes and the new version starts.
  /** @param {Bag} c @param {HTMLElement} msg @param {HTMLButtonElement} go */
  async function install(c, msg, go) {
    go.disabled = true; msg.textContent = I18N.t("update.checking");
    const ev = c.T().event;
    const un = ev ? await ev.listen("selfupdate-progress", (/** @type {Bag} */ e) => { msg.textContent = I18N.t("selfupdate.progress", { size: c.mb((e.payload || {}).bytes || 0) }); }) : null;
    const r = await c.call("selfupdate_install");
    if (un) un();
    if (r && r.status === "restarting") { msg.textContent = I18N.t("selfupdate.restarting"); return; }
    msg.textContent = I18N.t("selfupdate.error") + (r && r.detail ? ` (${r.detail})` : ""); go.remove();
  }
  return { release };
})();
