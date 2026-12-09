// @ts-strict
// @ts-check
// Desktop app only (window.MZLAB_DESKTOP, set by desktop-shim.js): update of the web part. The native side does the work
// (crates/mzlab-desktop/src/update.rs: manifest, only the changed files, SHA-256, atomic swap); this file only asks and shows.
// In a browser nothing here runs. A silent check at start (at most once a day) shows a small notice, never a dialog.
window.DESKUPD = (() => {
  const KEY = NOMI.KEY("upd.last"), DAY = 864e5, REL_LATEST = "https://github.com/Freeesta/mzlab/releases/latest", REL = "https://github.com/Freeesta/mzlab/actions/workflows/desktop.yml",
    BUILD_PAGE = "https://github.com/Freeesta/mzlab/releases/tag/app-prebuilt";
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
      show(EH(I18N.t("update.notice")), [["go", I18N.t("update.download")], closeBtn()]);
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
    + (SITO_PUBBLICO.scaricaApp && window.IMPCOMP ? IMPCOMP.sw(I18N.t("build.settings.label"), I18N.t("build.settings.title"), 'id="uip-build"', buildOn(), "") : "")
    + (window.IMPCOMP ? IMPCOMP.sw(I18N.t("selfupdate.bg.label"), I18N.t("selfupdate.bg.title"), 'id="uip-bg"', bgOn(), "") : "")
    + (window.IMPCOMP ? IMPCOMP.sw(I18N.t("selfupdate.quit.label"), I18N.t("selfupdate.quit.title"), 'id="uip-quit"', false, "") : "") : "";
  const bind = d => {
    const b = d.querySelector("#uip-upd"); if (b) b.onclick = () => { d.remove(); check(false); release(true); };
    const bk = d.querySelector("#uip-back"); if (bk) bk.onclick = () => { d.remove(); back(); };
    const g = /** @type {HTMLInputElement | null} */ (d.querySelector("#uip-bg"));
    if (g) g.onchange = () => { try { if (g.checked) localStorage.removeItem(NOMI.KEY("bg.off")); else localStorage.setItem(NOMI.KEY("bg.off"), "1"); } catch (_) { /* optional */ } };
    // «Install updates when I close mzLab»: the switch lives in Rust (it is read at close), off by default
    const q = /** @type {HTMLInputElement | null} */ (d.querySelector("#uip-quit"));
    if (q) { call("selfupdate_quit_get").then(v => { q.checked = v === true; }, () => {}); q.onchange = () => { call("selfupdate_quit_set", { on: q.checked }); }; }
    const s = /** @type {HTMLInputElement | null} */ (d.querySelector("#uip-build"));
    if (s) s.onchange = () => {
      try { if (s.checked) localStorage.setItem(NOMI.KEY("build.on"), "1"); else localStorage.removeItem(NOMI.KEY("build.on")); } catch (_) { /* optional */ }
      if (s.checked) build(true); else document.getElementById("buildbox")?.remove();
    };
  };

  // Small corner notice (release or build of main): text, download link, Close; Close remembers `seenVal` under `seenKey`.
  // seenKey "" = nothing remembered (the update box): Close only calls `onClose`.
  function corner(id, text, href, seenKey, seenVal, onClose) {
    const old = document.getElementById(id); if (old) old.remove();
    const d = document.createElement("div"); d.id = id; d.setAttribute("role", "status"); d.setAttribute("aria-live", "polite");
    const up = id === "buildbox" && document.getElementById("relbox") ? 84 : 12;      // both at once: the build notice sits above the release one
    d.style.cssText = `position:fixed;right:12px;bottom:${up}px;z-index:7000;max-width:320px;background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:6px;padding:8px 10px;box-shadow:0 2px 8px rgba(0,0,0,.2)`;
    const msg = document.createElement("div"); msg.textContent = text;
    const bar = document.createElement("div"); bar.style.cssText = "display:flex;gap:10px;margin-top:6px;justify-content:flex-end;align-items:center";
    const a = document.createElement("a"); a.href = href; a.target = "_blank"; a.rel = "noopener noreferrer"; a.textContent = I18N.t("release.get");
    const btn = document.createElement("button"); btn.type = "button"; btn.textContent = I18N.t("update.close");
    bar.append(a, btn); d.append(msg, bar);
    document.body.appendChild(d);
    // the timer (not marked as seen: it comes back at the next check) and Close both end in one close, so `onClose` runs once
    const shut = window.avvisoAuto ? avvisoAuto(d, { x: false, onClose: () => { if (onClose) onClose(); } }) : () => { d.remove(); if (onClose) onClose(); };
    btn.onclick = () => { if (seenKey) try { localStorage.setItem(NOMI.KEY(seenKey), seenVal); } catch (_) { /* optional */ } shut(); };
    return d;
  }

  // At most once a day per notice (qqq.<k>.last, written before asking)
  function due(k, force) {
    let last = 0; try { last = +(localStorage.getItem(NOMI.KEY(k + ".last")) || 0); } catch (_) { /* optional */ }
    if (!force && Date.now() - last <= DAY) return false;
    try { localStorage.setItem(NOMI.KEY(k + ".last"), String(Date.now())); } catch (_) { /* optional */ }
    return true;
  }
  // null on any error (offline, old binary): no notice
  async function call(cmd, args) { try { return JSON.parse(await T().core.invoke(cmd, args)); } catch (_) { return null; } }
  const ask = (k, cmd, force) => due(k, force) ? call(cmd) : Promise.resolve(null);
  const seenOf = k => { try { return localStorage.getItem(NOMI.KEY(k + ".seen")) || ""; } catch (_) { return ""; } };

  // Switch «Download updates in the background» (on by default; qqq.bg.off = "1" turns it off)
  const bgOn = () => { try { return localStorage.getItem(NOMI.KEY("bg.off")) !== "1"; } catch (_) { return true; } };
  // Newer release of the app: aggiorna-app.js
  // The updater's own check (latest.json of the latest release, a plain download) runs at every start: a release published after the day's
  // check would otherwise wait up to 24 h. Only the fallback question to GitHub's API (rate-limited) stays once a day (`daily`).
  const release = force => live() && SITO_PUBBLICO.scaricaApp
    ? loadScript("aggiorna-app.js").then(() => DESKUPDAPP.release({ call, corner, seenOf, mb, T, REL_LATEST, bgOn, daily: due("rel", force) }, force), () => {}) : Promise.resolve();

  // Opt-in (Settings switch, qqq.build.on, off by default): a newer build of main on the pre-release app-prebuilt. The native side
  // (command build_check) compares the commit the binary was built from with the tiny asset of that pre-release; closed = qqq.build.seen.
  const buildOn = () => { try { return localStorage.getItem(NOMI.KEY("build.on")) === "1"; } catch (_) { return false; } };
  async function build(force) {
    if (!live() || !SITO_PUBBLICO.scaricaApp || !buildOn()) return;
    const r = await ask("build", "build_check", force);
    if (!r || r.status !== "newer" || !/^[0-9a-f]{12}$/.test(r.commit || "") || r.commit === seenOf("build")) return;
    corner("buildbox", I18N.t("build.new", { commit: r.commit, date: r.date }), BUILD_PAGE, "build.seen", r.commit);
  }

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
