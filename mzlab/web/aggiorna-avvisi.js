// @ts-strict
"use strict";
// Lazy (loadScript("aggiorna-avvisi.js")) from aggiorna.js, desktop app with a public download only: the corner notices of a newer release
// of the app and (opt-in) of a newer build of main. aggiorna.js checks the desktop, the public download and the build switch before loading this.
const DESKNOTE = (() => {
  const DAY = 864e5, REL_LATEST = "https://github.com/Freeesta/mzlab/releases/latest", BUILD_PAGE = "https://github.com/Freeesta/mzlab/releases/tag/app-prebuilt";
  const T = () => /** @type {any} */ (window).__TAURI__;

  // Small corner notice (release or build of main): text, download link, Close; Close remembers `seenVal` under `seenKey`.
  function corner(id, text, href, seenKey, seenVal) {
    const old = document.getElementById(id); if (old) old.remove();
    const d = document.createElement("div"); d.id = id; d.setAttribute("role", "status"); d.setAttribute("aria-live", "polite");
    const up = id === "buildbox" && document.getElementById("relbox") ? 84 : 12;      // both at once: the build notice sits above the release one
    d.style.cssText = `position:fixed;right:12px;bottom:${up}px;z-index:7000;max-width:320px;background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:6px;padding:8px 10px;box-shadow:0 2px 8px rgba(0,0,0,.2)`;
    const msg = document.createElement("div"); msg.textContent = text;
    const bar = document.createElement("div"); bar.style.cssText = "display:flex;gap:10px;margin-top:6px;justify-content:flex-end;align-items:center";
    const a = document.createElement("a"); a.href = href; a.target = "_blank"; a.rel = "noopener noreferrer"; a.textContent = I18N.t("release.get");
    const btn = document.createElement("button"); btn.type = "button"; btn.textContent = I18N.t("update.close");
    bar.append(a, btn); d.append(msg, bar);
    btn.onclick = () => { try { localStorage.setItem(NOMI.KEY(seenKey), seenVal); } catch (_) { /* optional */ } d.remove(); };
    document.body.appendChild(d);
    if (window.avvisoAuto) avvisoAuto(d, { x: false });       // not marked as seen: it comes back at the next check
  }

  // At most once a day per notice (qqq.<k>.last, written before asking); the answer, or null when skipped or on any error.
  async function ask(k, cmd, force) {
    let last = 0; try { last = +(localStorage.getItem(NOMI.KEY(k + ".last")) || 0); } catch (_) { /* optional */ }
    if (!force && Date.now() - last <= DAY) return null;
    try { localStorage.setItem(NOMI.KEY(k + ".last"), String(Date.now())); } catch (_) { /* optional */ }
    try { return JSON.parse(await T().core.invoke(cmd)); } catch (_) { return null; }     // offline, old binary without the command: no notice
  }
  const seenOf = k => { try { return localStorage.getItem(NOMI.KEY(k + ".seen")) || ""; } catch (_) { return ""; } };

  // Newer release of the desktop app itself: the installers are not signed and nothing updates the binary, so the app only tells.
  // The request is made by the native side (command release_check, GitHub's public releases API, nothing of the user in it).
  // A notice closed for a version is not shown again for that version (qqq.rel.seen).
  async function release(force) {
    const r = await ask("rel", "release_check", force);
    if (!r || r.status !== "newer" || !r.version || r.version === seenOf("rel")) return;
    corner("relbox", I18N.t("release.new", { version: r.version }), REL_LATEST, "rel.seen", r.version);
  }

  // Opt-in (Settings switch, qqq.build.on, off by default): a newer build of main on the pre-release app-prebuilt. The native side
  // (command build_check) compares the commit the binary was built from with the tiny asset of that pre-release; closed = qqq.build.seen.
  async function build(force) {
    const r = await ask("build", "build_check", force);
    if (!r || r.status !== "newer" || !/^[0-9a-f]{12}$/.test(r.commit || "") || r.commit === seenOf("build")) return;
    corner("buildbox", I18N.t("build.new", { commit: r.commit, date: r.date }), BUILD_PAGE, "build.seen", r.commit);
  }

  return { release, build };
})();
