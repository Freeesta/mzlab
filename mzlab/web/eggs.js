// @ts-check
// Easter eggs: a few quiet jokes on screen only (first line of the search box, About box, a 3 s rainbow on the chromatograms, the m/z axis on 1 April).
// Never in a saved file: no export, report, image or mzML reads this module, and the axis title changes only while EXPORTING is false.
// To remove them all: delete this file, the «pal.egg.*» keys and the lines that name EGGS (carica.js, paletta.js, help.js, grafici.js).
(() => {
  const T = (/** @type {string} */ k) => I18N.t(k);
  // a quiet joke must never make an automated run (tests, screenshots) differ from one day or one try to the next
  const auto = () => typeof navigator !== "undefined" && !!navigator.webdriver;
  const KONAMI = ["ArrowUp", "ArrowDown", "ArrowDown", "ArrowLeft", "ArrowRight", "ArrowLeft", "ArrowRight", "b", "a"];      // the tail after the first ↑ (that key loads this file)
  /** the number a query stands for: «720», «720.0», «m/z 720», «mz 195.088»; NaN for anything else @param {string} q */
  const num = q => { const m = /^(?:m\/?z\s*)?(\d+(?:[.,]\d+)?)$/i.exec(q); return m ? Number(m[1].replace(",", ".")) : NaN; };

  /** The joke line for a query of the search box ({key, tip}), or null. Pure. @param {string} query */
  function line(query) {
    const q = query.trim(), w = q.toLowerCase(), x = num(q);
    if (q === "42") return { key: "pal.egg.42", tip: "" };
    if (w === "1337" || w === "leet") return { key: "pal.egg.leet", tip: "pal.egg.leet" };
    if (w === "c60" || w === "fullerene" || Math.abs(x - 720) <= 0.01) return { key: "pal.egg.c60", tip: "" };
    if (w === "coffee" || w === "caffeine" || w === "c8h10n4o2" || (/[.,]\d{2}/.test(q) && Math.abs(x - 195.0877) <= 0.0025)) return { key: "pal.egg.coffee", tip: "" };
    return null;
  }
  /** The html of that line, above the rows of the box: not an option (Enter and ↑ ↓ never stop on it). @param {string} query */
  function lineHtml(query) {
    const e = line(query);
    if (!e) return "";
    const tip = e.tip ? ` title="${EH(T(e.tip))}"` : "";
    return `<li class="pal-egg" role="presentation"${tip} style="display:block;padding:6px 12px;color:var(--muted);font-style:italic;cursor:default">${EH(T(e.key))}</li>`;
  }
  /** «Nothing found», now and then (one time in five) a film quote instead; always the plain text in automated runs. @param {string} plain @param {number} [r] */
  const empty = (plain, r = Math.random()) => (plain && !auto() && r < 0.2 ? T("pal.egg.empty") : plain);

  /** 1 April (local time) of the day `d`. @param {Date} d */
  const april1 = d => d.getMonth() === 3 && d.getDate() === 1;
  const api = {
    /** the day the jokes look at: a test may set it (then automated runs see it too) @type {Date | null} */
    today: /** @type {Date | null} */ (null),
    line, lineHtml, empty,
    /** The title of an axis as drawn ON SCREEN: on 1 April «m/z» becomes «m/z (approximately)». A saved image keeps the real title. Pure.
     * @param {string} t @param {boolean} exporting @param {Date} [d] */
    axis(t, exporting, d) {
      const day = d || api.today || (auto() ? null : new Date());
      return t === "m/z" && !exporting && day && april1(day) ? T("pal.egg.axis") : t;
    },
    /** The «Don't panic» button of the About box (help.js): a click shows 42 for two seconds. @param {HTMLElement} pop */
    about(pop) {
      const row = pop.querySelector(".hp-row");
      if (!row || row.querySelector("[data-egg]")) return;
      const b = document.createElement("button");
      b.type = "button"; b.className = "sec"; b.dataset.egg = "panic"; b.textContent = T("pal.egg.panic"); b.title = T("pal.egg.panic.tip");
      b.addEventListener("click", () => { b.textContent = "42"; setTimeout(() => { b.textContent = T("pal.egg.panic"); }, 2000); });
      row.appendChild(b);
    },
    /** 3 s of rainbow (and a little bounce, unless the system asks for less motion) on the chromatogram, XIC and MRM panels on screen. */
    dance() {
      const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
      const cvs = (typeof E !== "undefined" ? E.panels : []).filter((/** @type {any} */ p) => /^(chrom|xic|mrm)$/.test(p.type) && p.cv && p.cv.isConnected).map((/** @type {any} */ p) => /** @type {HTMLCanvasElement} */ (p.cv));
      const frames = still
        ? [{ filter: "hue-rotate(150deg) saturate(2)" }, { filter: "hue-rotate(150deg) saturate(2)" }]
        : [0, 1, 2, 3, 4, 5, 6].map(i => ({ filter: `hue-rotate(${i * 60}deg) saturate(2.5)`, transform: `scaleY(${i % 2 ? 1.06 : 0.97})`, transformOrigin: "50% 100%" }));
      for (const cv of cvs) cv.animate(frames, { duration: 3000, easing: "linear" });      // nothing is drawn again and nothing stays: the canvas is only shown through a filter
      return cvs.length;
    }
  };
  // the Konami code (↑↑↓↓←→←→BA), typed outside a field: the last keys are kept, at most as many as the code
  /** @type {string[]} */
  const keys = [];
  document.addEventListener("keydown", e => {
    const t = /** @type {HTMLElement | null} */ (e.target);
    if (e.ctrlKey || e.metaKey || e.altKey || (t && t.closest && t.closest("input, textarea, select, [contenteditable]"))) return;
    const k = e.key || "";      // synthetic events (autofill) may have no key
    keys.push(k.length === 1 ? k.toLowerCase() : k);
    if (keys.length > KONAMI.length) keys.shift();
    if (keys.join() === KONAMI.join()) { keys.length = 0; api.dance(); }
  }, true);
  window.EGGS = api;
})();
