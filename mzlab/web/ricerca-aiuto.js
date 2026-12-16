// @ts-strict
"use strict";
// Search: «how do I…» questions find the help notes (lazy, loadScript("ricerca-aiuto.js") from ricerca.js). The notes are the ones of the «?» buttons (help.js, HELP[key] =
// [title, body]); they are searched where they are, no copy. At least half of the typed words (without the filler words) must start a word of the note, one of them in its title; the title counts more than the
// body; the best three are listed. Enter opens the note next to its «?» button (a visible one, else at the top of the page). «cite» gives the reference to copy. No AI model.
const RICHELP = (() => {
  const FILLER = new Set(["how", "to", "do", "i", "can", "what", "is", "are", "the", "a", "an", "my", "of", "in", "on", "why", "does", "it", "me", "for", "and", "with", "this", "that", "where", "which", "show", "use"]);
  const strip = (/** @type {string} */ s) => String(s).replace(/<[^>]+>/g, " ").replace(/&[a-z]+;/g, " ");
  const words = (/** @type {string} */ s) => strip(s).toLowerCase().replace(/\bs\/n\b/g, "sn").split(/[^a-z0-9ΔΣ]+/).filter(Boolean);
  /** The typed words that carry meaning; a plural «s» does not count. */
  const key = (/** @type {string} */ q) => words(q).filter(w => w.length > 1 && !FILLER.has(w)).map(w => (w.length > 3 && w.endsWith("s") ? w.slice(0, -1) : w));
  /** `[score, id]` of the notes that hold every word, the best first (at most `max`). @param {string} q @param {Record<string, string[]>} notes */
  function find(q, notes, max = 3) {
    const k = key(q);
    if (k.length === 0) return [];
    /** @type {[number, string][]} */
    const out = [];
    for (const [id, [title, body]] of Object.entries(notes)) {
      const t = words(title || ""), b = words(body || "");
      let score = 0, hit = 0, inTitle = false;
      for (const w of k) {
        const inT = t.some(x => x.startsWith(w)), inB = b.some(x => x.startsWith(w));
        if (inT || inB) { hit++; score += inT ? 3 : 1; inTitle ||= inT; }
      }
      if (hit < Math.ceil(k.length / 2) || !(inTitle || hit >= 2)) score = 0;
      if (score > 0) out.push([score, id]);
    }
    return out.sort((a, b) => b[0] - a[0] || a[1].localeCompare(b[1])).slice(0, max);
  }
  const isCite = (/** @type {string} */ q) => words(q).some(w => /^(cite|citation|cit|bibtex|reference|doi)$/.test(w));
  /** Opens a note beside its «?» button; a note whose button is not on the page opens at the top of the page. */
  function open(/** @type {string} */ id) {
    const btns = /** @type {HTMLElement[]} */ ([...document.querySelectorAll(`[data-help="${id}"]`)]);
    const b = btns.find(x => x.offsetParent !== null);
    if (b) { b.click(); return; }
    const t = document.createElement("button"); t.className = "hq"; t.dataset.help = id; t.style.cssText = "position:fixed;left:50%;top:72px;opacity:0;pointer-events:none";
    document.body.appendChild(t); t.click(); t.remove();
  }
  /** @param {string} q  @param {(s: string) => string} esc  @param {string} chip  @param {string} icon  @param {(t: string) => void} copy  @returns {{ic: string, chip: string, html: string, detail: string, run: () => void}[]} */
  function rows(q, esc, chip, icon, copy) {
    const rs = [];
    if (isCite(q)) {
      const doiUrl = "https://doi.org/10.5281/zenodo.24946752"; // concept DOI in CITATION.cff
      const text = `${I18N.t("help.header.cite.text")} ${doiUrl}\nmzLab ${window.MZLAB_VERSION || "?"}`;
      rs.push({ ic: icon, chip, html: `<span class="pal-d">${esc(I18N.t("pal.help.cite"))}</span>`, detail: strip(String(text)).slice(0, 140), run: () => copy(text) });
    }
    if (words(q).length < 2) return rs;
    for (const [, id] of find(q, /** @type {Record<string, string[]>} */ (typeof HELP !== "undefined" ? HELP : {}))) {
      const [title, body] = /** @type {Record<string, string[]>} */ (HELP)[id], first = strip(body).trim().split(/(?<=[.!?])\s/)[0] || "";
      rs.push({ ic: icon, chip, html: `<span class="pal-d">${esc(strip(title).trim())}</span>`, detail: first.slice(0, 140), run: () => open(id) });
    }
    return rs;
  }
  return { rows, find, key, isCite };
})();
if (typeof window !== "undefined") /** @type {any} */ (window).RICHELP = RICHELP;
