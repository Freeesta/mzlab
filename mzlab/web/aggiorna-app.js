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
      const go = document.createElement("button"); go.type = "button"; go.textContent = I18N.t("selfupdate.install");
      go.onclick = () => install(c, /** @type {HTMLElement} */ (d.firstChild), go);
      /** @type {HTMLElement} */ (d.lastChild).prepend(go);
      return;
    }
    if (s && (s.status === "none" || s.status === "skipped")) return;
    const r = await c.call("release_check");
    if (!r || r.status !== "newer" || !r.version || r.version === c.seenOf("rel")) return;
    c.corner("relbox", I18N.t("release.new", { version: r.version }), c.REL_LATEST, "rel.seen", r.version);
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
