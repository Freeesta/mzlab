// Desktop app: on the start page, one button above the Recent list reopens the files of the last session («Reopen last session (N files)»). The app still starts empty:
// nothing reopens by itself. The engine keeps the list at every cold start (`session_last.rs`) and gives only a count and the names of files that are gone; one click
// registers the files again like a dialog and the page opens them. The button leaves with the start page once any file is open.
// Page only, loaded by desktop-shim.js inside the app (copied by prepare.py); the site restores its session from the browser's storage.

/** @param {any} tau window.__TAURI__ @param {(f: { id: number, name: string, size: number }) => File} toFile @param {(files: File[]) => void} give hands the files to the page */
export function mount(tau, toFile, give) {
  if (!tau || !tau.core) return;
  const t = (/** @type {string} */ k, /** @type {Record<string, unknown>} */ p = {}) => /** @type {any} */ (window).I18N.t(k, p);
  const g = /** @type {any} */ (window);
  const catalogIn = async () => { for (let i = 0; i < 200 && g.I18N.rest; i++) await new Promise(r => setTimeout(r, 50)); };      // the texts are in the rest of the catalog
  const anchor = document.getElementById("recent") || document.getElementById("demo");
  if (!anchor || !anchor.parentNode) return;
  const box = document.createElement("div");
  box.id = "last-session"; box.className = "sm"; box.hidden = true;
  anchor.before(box);
  async function draw() {
    await catalogIn();
    /** @type {{ n: number, missing: string[] }} */ let v = { n: 0, missing: [] };
    try { v = await tau.core.invoke("session_last"); } catch (_) { /* no session: no button */ }
    box.replaceChildren();
    const open = document.querySelectorAll("#flst > :not(#fl-up)").length > 0;          // files already open: nothing to reopen
    box.hidden = !v.n || open;
    if (!v.n || open) return;
    const b = document.createElement("button");
    b.type = "button"; b.className = "bt"; b.textContent = v.n === 1 ? t("session.reopen.one") : t("session.reopen", { n: v.n });
    b.onclick = async () => {
      b.disabled = true;
      try {
        const r = await tau.core.invoke("session_reopen");
        if (r.files.length) await give(r.files.map(toFile));
        else b.disabled = false;
        if (r.missing.length && typeof g.toast === "function") g.toast(t("session.missing", { names: r.missing.join(", ") }));
      } catch (_) { b.disabled = false; if (typeof g.toast === "function") g.toast(t("session.failed")); }
    };
    box.append(b);
  }
  draw();
  setTimeout(draw, 3000);                  // the engine writes the snapshot of the run that ended while it starts: ask again once it is surely done
  addEventListener("focus", draw);          // a file moved or removed meanwhile
  return draw;
}
