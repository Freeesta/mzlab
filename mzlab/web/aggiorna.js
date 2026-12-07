// @ts-strict
// @ts-check
// Desktop app only (window.MZLAB_DESKTOP, set by desktop-shim.js): update of the web part. The native side does the work
// (crates/mzlab-desktop/src/update.rs: manifest, only the changed files, SHA-256, atomic swap); this file only asks and shows.
// In a browser nothing here runs. A silent check at start (at most once a day) shows a small notice, never a dialog.
window.DESKUPD = (() => {
  const KEY = NOMI.KEY("upd.last"), DAY = 864e5, REL = "https://github.com/Freeesta/mzlab/actions/workflows/desktop.yml";
  const T = () => window.__TAURI__;
  const live = () => !!(window.MZLAB_DESKTOP && T() && T().core);
  const mb = b => I18N.fix(b / 1e6, 1);
  let box = null, busy = false, quiet = false, ver = "", prev = "";     // quiet: the check in flight is the silent one

  function show(html, buttons, title) {
    if (!box || !box.isConnected) {
      box = document.createElement("div"); box.id = "updbox"; box.setAttribute("role", "status"); box.setAttribute("aria-live", "polite");
      box.style.cssText = "position:fixed;left:12px;bottom:12px;z-index:7000;max-width:360px;background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:6px;padding:8px 10px;box-shadow:0 2px 8px rgba(0,0,0,.2)";
      document.body.appendChild(box);
    }
    box.innerHTML = (title ? `<div style="font-weight:600;margin-bottom:4px">${title}</div>` : "") + `<div>${html}</div>` +
      `<div style="display:flex;gap:6px;margin-top:6px;justify-content:flex-end">${buttons.map(b => `<button type="button" data-a="${b[0]}">${b[1]}</button>`).join("")}</div>`;
    box.querySelectorAll("button").forEach(b => { b.onclick = () => ACT[b.dataset.a](); });
    return box;
  }
  const close = () => { if (box) { box.remove(); box = null; } };
  const closeBtn = () => ["close", I18N.t("update.close")];
  // errors: lazy (aggiorna-errore.js)
  const fail = r => loadScript("aggiorna-errore.js").then(() => DESKUPDERR.fail({ show, closeBtn, box: () => box, ver: () => ver }, r), () => show(EH(I18N.t("update.error.io")), [closeBtn()]));

  function offer(r, silent) {
    if (r.version) ver = r.version;
    if (r.status === "uptodate") { if (silent) return; show(EH(I18N.t("update.uptodate")), [closeBtn()]); }
    else if (r.status === "available") {
      if (silent && r.version && r.version === lsGet("upd.bad")) return;       // failed here: offered only on request
      show(EH(I18N.t("update.available", { files: r.files, size: mb(r.bytes) })), [["go", I18N.t("update.download")], closeBtn()], silent ? I18N.t("update.notice") : "");
    } else if (r.status === "newapp") {
      // no public download: text without the link
      const pub = SITO_PUBBLICO.scaricaApp;
      show(EH(I18N.t(pub ? "update.newapp" : "update.newapp.nolink", { min: r.min })) + (pub ? `<br><a href="${REL}" target="_blank" rel="noopener noreferrer">${REL}</a>` : ""), [closeBtn()]);
    } else if (!silent) fail(r);
  }

  async function check(silent) {
    if (!live()) return;
    // a click during the silent check takes it over: same answer, shown as a dialog
    if (busy) {
      if (quiet && !silent) { quiet = false; show(EH(I18N.t("update.checking")), []); }
      return;
    }
    busy = true; quiet = silent;
    if (!silent) show(EH(I18N.t("update.checking")), []);
    try {
      const r = JSON.parse(await T().core.invoke("update_check"));
      if (r.error_key !== "update.error.offline") try { localStorage.setItem(KEY, String(Date.now())); } catch (_) { /* optional */ }
      offer(r, quiet);
    }
    catch (_) { if (!quiet) show(EH(I18N.t("update.error.io")), [closeBtn()]); }
    busy = false;
  }

  async function go() {
    if (busy) return;
    busy = true;
    show(EH(I18N.t("update.checking")), []);
    let un = null;
    try {
      if (T().event) un = await T().event.listen("update-progress", ev => {
        const p = ev.payload || {};
        show(EH(I18N.t("update.progress", { done: p.done, total: p.total, size: mb(p.bytes || 0) })), []);
      });
      const r = JSON.parse(await T().core.invoke("update_apply"));
      if (r.status === "ready") show(EH(I18N.t("update.ready")), [["restart", I18N.t("update.restart")], closeBtn()]);
      else fail(r);
    } catch (_) { show(EH(I18N.t("update.error.io")), [closeBtn()]); }
    if (un) un();
    busy = false;
  }

  // return to the previous version: lazy
  const ctx = { show, closeBtn, setPrev: v => { prev = v; } };
  const later = f => loadScript("aggiorna-indietro.js").then(() => DESKBACK[f](ctx), () => {});
  const state = () => later("state"), back = () => later("back");
  const lsGet = k => { try { return localStorage.getItem(NOMI.KEY(k)) || ""; } catch (_) { return ""; } };

  const ACT = { close, go, copy: () => DESKUPDERR.copy(), restart: () => T().core.invoke("update_restart") };

  // row of the settings popup (only in the desktop app)
  const row = () => live() ? `<div class="imp-fld" title="${I18N.t("update.settings.title")}"><span><span class="ic">${window.IMPCOMP ? IMPCOMP.GICON.update : ""}</span>${I18N.t("update.settings.label")}</span><span style="display:flex;gap:6px">${prev ? `<button id="uip-back" type="button">${I18N.t("update.back.button")}</button>` : ""}<button id="uip-upd" type="button">${I18N.t("update.settings.button")}</button></span></div>`
    + (SITO_PUBBLICO.scaricaApp && window.IMPCOMP ? IMPCOMP.sw(I18N.t("build.settings.label"), I18N.t("build.settings.title"), 'id="uip-build"', buildOn(), "") : "") : "";
  const bind = d => {
    const b = d.querySelector("#uip-upd"); if (b) b.onclick = () => { d.remove(); check(false); };
    const bk = d.querySelector("#uip-back"); if (bk) bk.onclick = () => { d.remove(); back(); };
    const s = /** @type {HTMLInputElement | null} */ (d.querySelector("#uip-build"));
    if (s) s.onchange = () => {
      try { if (s.checked) localStorage.setItem(NOMI.KEY("build.on"), "1"); else localStorage.removeItem(NOMI.KEY("build.on")); } catch (_) { /* optional */ }
      if (s.checked) build(true); else document.getElementById("buildbox")?.remove();
    };
  };

  // release and build notices (corner boxes): lazy (aggiorna-avvisi.js)
  const buildOn = () => { try { return localStorage.getItem(NOMI.KEY("build.on")) === "1"; } catch (_) { return false; } };
  const note = (f, force) => live() && SITO_PUBBLICO.scaricaApp ? loadScript("aggiorna-avvisi.js").then(() => DESKNOTE[f](force), () => {}) : Promise.resolve();
  const release = force => note("release", force), build = force => buildOn() ? note("build", force) : Promise.resolve();

  function auto() {
    if (!live()) return;
    state();
    let last = 0; try { last = +(localStorage.getItem(KEY) || 0); } catch (_) { /* optional */ }
    if (Date.now() - last > DAY) setTimeout(() => check(true), 4000);
    setTimeout(() => release(false), 6000);
    setTimeout(() => build(false), 7000);
  }
  addEventListener("load", auto);
  return { row, bind, check, release, build, state };
})();
