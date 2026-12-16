// Desktop app only (prepare.py puts it after desktop-shim.js): the macOS menu bar sends `menu-action` with an id (src/menu_table.rs) and this table
// runs the action the page already has, by the same entry point as its button or shortcut. The ids of this table are the ones of the menu, no others.
(() => {
  const T = window.__TAURI__;
  if (!T || !T.event) return;
  const g = window;
  const click = sel => { const b = document.querySelector(sel); if (b && !b.disabled) b.click(); };
  const view = v => { if (typeof g.setView === "function") g.setView(v); };
  const inView = v => typeof g.S !== "undefined" && g.S.view === v;
  // a page that must be on Data first (the loading screen and the file list live there)
  const onData = fn => { if (!inView("data")) { view("data"); setTimeout(fn, 150); } else fn(); };
  const example = key => onData(() => { if (typeof g.upload === "function" && typeof DEMO_SETS !== "undefined") g.upload([], "data", DEMO_SETS[key]); });
  const theme = v => { if (typeof g.uipDo !== "function") return; g.uipDo(() => { g.UIP.theme = v; }); g.uipSave(); g.TEMASOFT.run(g.uipApply); };
  const form = id => { click("#np-set"); setTimeout(() => click("#uip-" + id + "btn"), 120); };
  const ACT = {
    "app.settings": () => click("#np-set"),
    "file.open": () => onData(async () => { if (g.MZLAB_PICK_FILES && typeof g.upload === "function") { const f = await g.MZLAB_PICK_FILES(); if (f.length) g.upload(f, "data"); } }),
    "file.folder": () => onData(() => { if (typeof CartPunt !== "undefined" && (CartPP.supported() || CartPP.S.native)) CartPunt.choose(); else click("#cartpick"); }),
    "file.example.full": () => example("full"),
    "file.example.ms2": () => example("ms2"),
    "file.example.mrm": () => example("mrm"),
    "file.example.hrms": () => example("hrms"),
    "file.example.gc": () => example("gc"),
    "file.export": () => { if (g.AZIONI) g.AZIONI.run("app.esporta", { view: (g.S && g.S.view) || "data", p: g.E && g.E.active }); },
    "file.closeall": () => click("#np-closeall"),
    "view.data": () => view("data"),
    "view.draw": () => view("draw"),
    "view.sidebar": () => { if (g.AZIONI) g.AZIONI.run("app.pannelli", { view: (g.S && g.S.view) || "data" }); },
    "view.theme.auto": () => theme("auto"),
    "view.theme.light": () => theme("light"),
    "view.theme.dark": () => theme("dark"),
    "help.tour": () => {
      if (!g.TOUR || (g.BANCO && g.BANCO.on())) return;
      if (inView("draw")) { g.TOUR.disegno(); return; }
      onData(() => { if (g.E && g.E.files.length) g.TOUR.inizia(1, 0); else g.TOUR.caricaEsempio(); });
    },
    "help.update": () => { if (g.DESKUPD) { g.DESKUPD.check(false); g.DESKUPD.release(true); } },
    "help.bug": () => form("bug"),
    "help.suggest": () => form("sug"),
  };
  T.event.listen("menu-action", ev => { const f = ACT[ev.payload]; if (f) f(); });
  // Windows and Linux have no menu bar: the keys of the macOS menu (Cmd -> Ctrl, from the same table: `menu_keys`) run the same entries. The system's own items go to the window.
  const W = T.window && T.window.getCurrentWindow && T.window.getCurrentWindow();
  const full = async () => { if (!W) return; const on = !(await W.isFullscreen()); await W.setFullscreen(on); document.documentElement.classList.toggle("desk-fs", on); };
  const STD = { std_fullscreen: full, std_close: () => W && W.close(), std_quit: () => W && W.close() };
  const down = (keys, e) => {
    if (e.defaultPrevented || e.altKey || e.isComposing) return;
    for (const k of keys) {
      const p = k.combo.split("+"), key = p[p.length - 1];
      const mods = p.slice(0, -1);
      if ((mods.includes("Ctrl") !== (e.ctrlKey || e.metaKey)) || (mods.includes("Shift") !== e.shiftKey)) continue;
      if (e.key.toLowerCase() !== key.toLowerCase()) continue;
      const run = k.id.startsWith("std.") ? STD[k.id.replace(".", "_")] : ACT[k.id];
      if (!run) continue;
      e.preventDefault(); run();
      return;
    }
  };
  // the chemical editor is a frame with its own keyboard: its window gets the same keys, or none would answer while a molecule is being drawn
  const frame = (keys, f) => { try { if (f && f.id === "kframe" && f.contentWindow) f.contentWindow.addEventListener("keydown", e => down(keys, e)); } catch (_) { /* a frame that cannot be read has no keys */ } };
  T.core.invoke("menu_keys").then(keys => {
    if (!Array.isArray(keys) || !keys.length) return;
    addEventListener("keydown", e => down(keys, e));
    frame(keys, document.getElementById("kframe")); document.addEventListener("load", e => frame(keys, e.target), true);
  }).catch(() => { /* no list: no keys */ });
})();
