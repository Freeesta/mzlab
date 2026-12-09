// @ts-strict
"use strict";
// Lazy (loadScript("aggiorna-app.js")) from aggiorna.js: the notice of a newer release of the desktop app. Where the binary can update itself
// (Tauri updater, our own key; crates/mzlab-desktop/src/selfupdate_app.rs) it has «Install and restart»; otherwise (.deb, a build without the
// key, an older binary) only the download link (command release_check, GitHub's public releases API). Closed: the self-update box collapses to a
// lasting chip (qqq.rel.pending = the version waiting); the plain link notice stays closed for a version = qqq.rel.seen.
const DESKUPDAPP = (() => {
  /** @param {Bag} c @param {boolean} force */
  async function release(c, force) {
    const s = await c.call("selfupdate_check", { silent: !force });
    const pend = (/** @type {string} */ v) => { try { if (v) localStorage.setItem(NOMI.KEY("rel.pending"), v); else localStorage.removeItem(NOMI.KEY("rel.pending")); } catch (_) { /* optional */ } };
    if (s && (s.status === "none" || s.status === "skipped")) { pend(""); document.getElementById("updchip")?.remove(); }
    if (s && s.rolled) c.corner("rolledbox", I18N.t("selfupdate.rolled", { version: s.rolled.version, back: s.rolled.back_to }), c.REL_LATEST, "rolled.seen", s.rolled.version);
    if (s && s.status === "newer" && s.version) {
      pend(s.version);
      // Closing the box only collapses it to the chip: the version stays visible until it is installed
      const chip = () => { if (!document.getElementById("updchip")) chipOf(() => open(false)); };
      const open = (/** @type {boolean} */ quiet) => {
      document.getElementById("updchip")?.remove();
      if (quiet) { chip(); return; }
      const d = /** @type {HTMLElement} */ (c.corner("relbox", I18N.t("release.new", { version: s.version }), c.REL_LATEST, "", "", chip));
      const msg = /** @type {HTMLElement} */ (d.firstChild), bar = /** @type {HTMLElement} */ (d.lastChild);
      const go = document.createElement("button"); go.type = "button"; go.textContent = I18N.t("selfupdate.install");
      go.onclick = () => install(c, msg, go);
      bar.prepend(go);
      if (c.bgOn()) background(c, msg, go, bar);
      };
      // a start with the chip already earned (box seen in an earlier run, or the daily check not due): chip first
      open(!force && !!c.seenOf("rel.box") && c.seenOf("rel.box") === s.version);
      try { localStorage.setItem(NOMI.KEY("rel.box.seen"), s.version); } catch (_) { /* optional */ }
      return;
    }
    if (s && (s.status === "none" || s.status === "skipped")) return;
    if (!c.daily) return;
    const r = await c.call("release_check");
    if (!r || r.status !== "newer" || !r.version || r.version === c.seenOf("rel")) return;
    c.corner("relbox", I18N.t("release.new", { version: r.version }), c.REL_LATEST, "rel.seen", r.version);
  }
  // The lasting chip: bottom right, a pill with the download icon and «New version available»; the click opens the box again.
  /** @param {() => void} onOpen */
  function chipOf(onOpen) {
    const b = document.createElement("button"); b.id = "updchip"; b.type = "button"; b.className = "updchip";
    b.setAttribute("aria-label", I18N.t("selfupdate.chip.aria"));
    b.style.cssText = "position:fixed;right:12px;bottom:12px;z-index:7000;display:inline-flex;align-items:center;gap:6px;min-height:28px;padding:4px 10px;border:1px solid var(--line);border-radius:14px;background:var(--panel);color:var(--ink);box-shadow:0 2px 8px rgba(0,0,0,.2);cursor:pointer";
    b.innerHTML = '<svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2v8M4.5 7 8 10.5 11.5 7M3 13.5h10"/></svg><span class="lb"></span>';
    /** @type {HTMLElement} */ (b.querySelector(".lb")).textContent = I18N.t("selfupdate.chip");
    b.onclick = () => { b.remove(); onOpen(); };
    document.body.appendChild(b);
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
    const orig = msg.textContent; go.disabled = true; msg.textContent = I18N.t("update.checking");
    const ev = c.T().event;
    const un = ev ? await ev.listen("selfupdate-progress", (/** @type {Bag} */ e) => { msg.textContent = I18N.t("selfupdate.progress", { size: c.mb((e.payload || {}).bytes || 0) }); }) : null;
    const busy = await c.call("selfupdate_busy");    // jobs running: ask before the install cuts them («Later» restores the box itself)
    const cmd = busy && busy.total > 0 ? (await loadScript("aggiorna-lavori.js"), await DESKUPDBUSY.choose(c, msg, go, busy, orig)) : "selfupdate_install";
    const r = cmd ? await c.call(cmd) : { status: "cancelled" };
    if (un) un();
    if (r && r.status === "cancelled") return;
    if (r && r.status === "restarting") { msg.textContent = I18N.t("selfupdate.restarting"); return; }
    msg.textContent = I18N.t("selfupdate.error") + (r && r.detail ? ` (${r.detail})` : ""); go.remove();
  }
  return { release };
})();
