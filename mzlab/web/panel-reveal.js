// Lazy helpers of the panel number chips, the follow menu and full screen (loaded by loadScript on first use, so the start-up weight stays flat).
// revealPanel: a chip click scrolls its target into view if it is off screen and flashes it for 0.5 s; nothing moves.
// fsBack: closing a full-screen panel puts the page scroll back at once (no smooth scroll).
/** @param {any} q */
function revealPanel(q) {
  const el = q && q.el; if (!el) return;
  const r = el.getBoundingClientRect(), top = hdrH();
  if (r.top < top || r.bottom > innerHeight) window.scrollTo({ top: Q("#dpanels").getBoundingClientRect().top + scrollY + q.y - top - 12, behavior: "smooth" });
  el.classList.remove("pn-hit"); void el.offsetWidth; el.classList.add("pn-hit"); clearTimeout(el._hit); el._hit = setTimeout(() => el.classList.remove("pn-hit"), 500);
}
/** @param {number} y */
function fsBack(y) { const go = () => scrollTo({ top: y, behavior: "instant" }); go(); FRAME.next(go); }
// the follow menu of a spectrum (which chromatogram drives it, or none); the stub followMenu() is in pannelli.js
// What a candidate panel shows now: "file · trace" (file name cut in the middle, the whole text is in the tooltip).
function followWhat(/** @type {Pannello} */ q) {
  const fs = plotFiles(q), cut = (/** @type {string} */ s) => s.length > 26 ? s.slice(0, 14) + "\u2026" + s.slice(-10) : s;
  const trs = q.type === "chrom" ? [kindUp(q) || "TIC"]
    : q.type === "xic" ? (q.traces || []).map((/** @type {Traccia} */ t) => "XIC " + (t.label || "m/z " + t.mz.toFixed(mzd(q))))
    : (q.traces || []).map((/** @type {Traccia} */ t) => "MRM " + (t.label || t.tr));
  const tr = trs.length > 2 ? trs.slice(0, 2).join(", ") + ` +${trs.length - 2}` : trs.join(", ");
  const full = [fs.map((/** @type {MzFile} */ f) => f.label).join(", "), trs.join(", ")].filter(Boolean).join(" \u00b7 ");
  return { short: [fs.length === 1 ? cut(fs[0].label) : fs.length ? I18N.t("export.file.files", { n: fs.length }) : "", tr].filter(Boolean).join(" \u00b7 "), full };
}
function followMenuL(/** @type {Pannello} */ p, /** @type {MouseEvent} */ e) {  // which chromatogram of the tab drives the spectrum, or none
  const back = () => { /** @type {HTMLElement | null} */ (p.el && p.el.querySelector(".ppair.fol"))?.focus(); };  // the tag is rebuilt: focus back to it (with the mouse and touch too, never to the body)
  const cands = E.panels.filter((/** @type {Pannello} */ q) => ["chrom", "xic", "mrm"].includes(q.type) && (q.tab || E.tab) === (p.tab || E.tab) && q.el);
  const notes = cands.map(followWhat);
  menu(e, [...cands.map((/** @type {Pannello} */ q) => ({ label: (p.link === q.id ? "\u2713 " : "") + I18N.t("spec.follow.item", { n: q.num || "?", title: ptitle(q.title) }), fn: () => { spLinkFollow(p, q); back(); } })),
    ...(cands.length ? ["-"] : []), { label: (p.link ? "" : "\u2713 ") + I18N.t("spec.follow.menu.none"), fn: () => { spLinkFreeze(p); uiSave(); back(); } }]);
  // second line of each panel entry: what that panel shows (the entry keeps one accessible name: both lines)
  [...Q("#ctx").querySelectorAll("[role=menuitem]")].slice(0, cands.length).forEach((el, i) => {
    const n = notes[i]; if (!n.short) return;
    const l1 = el.textContent, sub = document.createElement("span"); sub.className = "ctx-note"; sub.textContent = n.short;
    const top = document.createElement("span"); top.textContent = l1;
    el.replaceChildren(top, sub); el.classList.add("ctx-two"); el.title = l1 + "\n" + n.full;
  });
}
