// @ts-strict
"use strict";
// Context help: every <button class="hq" data-help="key"> opens a short explanation (HELP[key]) next to it.
// Texts for students, in the catalogs (keys help.<key>.title / .body). To add one: a key here and a "?" button where it is needed. Classic script.
const HELP = {
  "start": [I18N.t("help.start.title"), I18N.t("help.start.body")],
  "compressione": [I18N.t("help.compressione.title"), I18N.t("help.compressione.body")],
  "filegrandi": [I18N.t("help.filegrandi.title"), I18N.t("help.filegrandi.body")],
  "files": [I18N.t("help.files.title"), I18N.t("help.files.body")],
  "toolbar": [I18N.t("help.toolbar.title"), I18N.t("help.toolbar.body")],
  "nav": [I18N.t("help.nav.title"), I18N.t("help.nav.body")],
  "tools": [I18N.t("help.tools.title"), I18N.t("help.tools.body")],
  "prop": [I18N.t("help.prop.title"), I18N.t("help.prop.body")],
  "scorrimento": [I18N.t("help.scorrimento.title"), I18N.t("help.scorrimento.body")],
  "pnl-chrom": [I18N.t("help.pnlChrom.title"), I18N.t("help.pnlChrom.body")],
  "pnl-spec": [I18N.t("help.pnlSpec.title"), I18N.t("help.pnlSpec.body")],
  "pnl-xic": [I18N.t("help.pnlXic.title"), I18N.t("help.pnlXic.body")],
  "pnl-mrm": [I18N.t("help.pnlMrm.title"), I18N.t("help.pnlMrm.body")],
  "sn": [I18N.t("help.sn.title"), I18N.t("help.sn.body")],
  "pnl-map": [I18N.t("help.pnlMap.title"), I18N.t("help.pnlMap.body")],
  "mappa": [I18N.t("help.mappa.title"), I18N.t("help.mappa.body")],
  "origine": [I18N.t("help.origine.title"), I18N.t("help.origine.body")],
  "liste": [I18N.t("help.liste.title"), I18N.t("help.liste.body")],
  "losses": [I18N.t("help.losses.title"), I18N.t("help.losses.body")],
  // the build line: version, short commit and commit date (a build of main says which main it is), then the minimum computer (docs/agenti/requirements.md)
  "header": ["", `<img class="logo" src="static/logo-64.png" width="32" height="32" alt="${window.APP_NAME || ""}" title="${window.APP_NAME || ""}" tabindex="0" role="button" style="float:left;margin:0 10px 4px 0">` + I18N.t("help.header.body") + `<p style="margin:8px 0 0" class="muted">${I18N.t("help.header.build", { version: window.MZLAB_BUILD || window.MZLAB_VERSION || "?", commit: (window.MZLAB_COMMIT || "dev").slice(0, 7), date: window.MZLAB_DATE || "?" })}</p><p style="margin:8px 0 0" class="muted">${I18N.t("help.header.legal")} <a href="https://github.com/Freeesta/mzlab/blob/main/LEGAL.md" target="_blank" rel="noopener">${I18N.t("help.header.legal.link")}</a></p><div class="hp-row">${window.MZLAB_DESKTOP || window.MZLAB_LAB ? "" : I18N.t("help.header.download")}${SITO_PUBBLICO.scaricaApp && !window.MZLAB_DESKTOP && !window.MZLAB_LAB ? `<a href="https://github.com/Freeesta/mzlab/releases/tag/app-prebuilt" target="_blank" rel="noopener">${I18N.t("help.header.app")}</a>` : ""}<button type="button" class="sec" data-cite title="${I18N.t("help.header.cite.tip")}">${I18N.t("help.header.cite")}</button></div>`],
};

(() => {
  const pop = document.createElement("div"); pop.id = "helppop"; pop.hidden = true; pop.setAttribute("role", "dialog");   // a named non-modal dialog: screen readers announce it and it is not loose content outside the landmarks
  document.body.appendChild(pop);
  let cur = null;
  const close = () => { pop.hidden = true; cur = null; };
  // How to cite: the same line as `mzlab-cli --version` (version, address, concept DOI), copied in one click
  pop.addEventListener("click", async e => { const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("[data-cite]")); if (!b) return;
    try { await clipboardCopy({ "text/plain": `mzLab ${window.MZLAB_VERSION || "?"}, https://github.com/Freeesta/mzlab, DOI: 10.5281/zenodo.24946752` }); const t = b.textContent; b.textContent = I18N.t("help.header.copied"); setTimeout(() => { b.textContent = t; }, 1500); } catch (_) { /* no clipboard: nothing to say */ } });
  document.addEventListener("click", e => {
    const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest(".hq[data-help]"));
    if (!b) { if (!pop.contains(/** @type {Node} */ (e.target))) close(); return; }
    e.preventDefault(); e.stopPropagation();
    if (cur === b) return close();
    const key = /** @type {string} */ (b.dataset.help), mk = /^modo-(full|ms2|mrm)$/.exec(key);
    const h = mk && typeof QMODI !== "undefined" ? [QMODI.M[ESP.didattica(mk[1])].name, QMODI.html(ESP.didattica(mk[1]))] : HELP[key]; if (!h) return;
    pop.classList.toggle("wide", !!mk); pop.classList.remove("guide"); pop.classList.toggle("nt", !h[0]);
    // no title for the "Informazioni" box (key header)
    pop.innerHTML = `<div class="hp-t"><b>${h[0]}</b><button class="x" title="${I18N.t("help.close")}" aria-label="${I18N.t("help.close")}">&times;</button></div><div>${h[1]}</div>`;
    pop.querySelector(".x").onclick = close; pop.setAttribute("aria-label", h[0] ? String(h[0]).replace(/<[^>]+>/g, "") : (b.getAttribute("aria-label") || b.title || ""));
    pop.hidden = false; cur = b;
    const r = b.getBoundingClientRect(), w = pop.offsetWidth, hgt = pop.offsetHeight;
    let left = Math.min(innerWidth - w - 8, Math.max(8, r.left - 12)), top = r.bottom + 6;
    if (top + hgt > innerHeight - 8) top = Math.max(8, r.top - hgt - 6);
    pop.style.left = left + "px"; pop.style.top = top + "px";
  }, true);
  document.addEventListener("keydown", e => { if (e.key === "Escape") close(); });
  addEventListener("scroll", e => { if (!pop.contains(/** @type {Node} */ (e.target))) close(); }, true);
})();
// the download button under the drop zone is for the site: inside the desktop app it makes no sense
{ const rm = () => { if (window.MZLAB_DESKTOP || window.MZLAB_LAB) document.getElementById("dlrow")?.remove(); }; if (document.readyState === "loading") addEventListener("DOMContentLoaded", rm); else rm(); }

};

(() => {
  const pop = document.createElement("div"); pop.id = "helppop"; pop.hidden = true; pop.setAttribute("role", "dialog");   // a named non-modal dialog: screen readers announce it and it is not loose content outside the landmarks
  document.body.appendChild(pop);
  let cur = null;
  const close = () => { pop.hidden = true; cur = null; };
  // How to cite: the same line as `mzlab-cli --version` (version, address, concept DOI), copied in one click
  pop.addEventListener("click", async e => { const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("[data-cite]")); if (!b) return;
    try { await clipboardCopy({ "text/plain": `mzLab ${window.MZLAB_VERSION || "?"}, https://github.com/Freeesta/mzlab, DOI: 10.5281/zenodo.24946752` }); const t = b.textContent; b.textContent = I18N.t("help.header.copied"); setTimeout(() => { b.textContent = t; }, 1500); } catch (_) { /* no clipboard: nothing to say */ } });
  document.addEventListener("click", e => {
    const b = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest(".hq[data-help]"));
    if (!b) { if (!pop.contains(/** @type {Node} */ (e.target))) close(); return; }
    e.preventDefault(); e.stopPropagation();
    if (cur === b) return close();
    const key = /** @type {string} */ (b.dataset.help), mk = /^modo-(full|ms2|mrm)$/.exec(key);
    const h = mk && typeof QMODI !== "undefined" ? [QMODI.M[ESP.didattica(mk[1])].name, QMODI.html(ESP.didattica(mk[1]))] : HELP[key]; if (!h) return;
    pop.classList.toggle("wide", !!mk); pop.classList.remove("guide"); pop.classList.toggle("nt", !h[0]);
    // no title for the "Informazioni" box (key header)
    pop.innerHTML = `<div class="hp-t"><b>${h[0]}</b><button class="x" title="${I18N.t("help.close")}" aria-label="${I18N.t("help.close")}">&times;</button></div><div>${h[1]}</div>`;
    pop.querySelector(".x").onclick = close; pop.setAttribute("aria-label", h[0] ? String(h[0]).replace(/<[^>]+>/g, "") : (b.getAttribute("aria-label") || b.title || ""));
    pop.hidden = false; cur = b;
    const r = b.getBoundingClientRect(), w = pop.offsetWidth, hgt = pop.offsetHeight;
    let left = Math.min(innerWidth - w - 8, Math.max(8, r.left - 12)), top = r.bottom + 6;
    if (top + hgt > innerHeight - 8) top = Math.max(8, r.top - hgt - 6);
    pop.style.left = left + "px"; pop.style.top = top + "px";
  }, true);
  document.addEventListener("keydown", e => { if (e.key === "Escape") close(); });
  addEventListener("scroll", e => { if (!pop.contains(/** @type {Node} */ (e.target))) close(); }, true);
})();
// the download button under the drop zone is for the site: inside the desktop app it makes no sense
{ const rm = () => { if (window.MZLAB_DESKTOP || window.MZLAB_LAB) document.getElementById("dlrow")?.remove(); }; if (document.readyState === "loading") addEventListener("DOMContentLoaded", rm); else rm(); }
