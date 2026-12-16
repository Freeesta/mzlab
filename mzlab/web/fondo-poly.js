// @ts-strict
// Polynomial background of a chromatogram trace (the engine side is `Fondo::Poly`, QUALITA.fondo mode 5): the menu entry, the chip with its three fields
// (order, percent of points below the curve, tolerance), the «show fit» view and the fitted line. State: p.fondo = { mode: "poly", order, below, tol, show?, w, ib: null }.
// With «show fit» the trace stays raw and the fitted line is drawn over it (s.fit = raw - corrected, set in corrected() of grafici.js). Classic script, loaded after fondo-piatto.js.
const FONDOPOLY = (() => {
  /** Defaults of the engine (`poly` with no options). */
  const DEF = { order: 3, below: 10, tol: 0.001 };
  /** Limits of the fields, as the engine checks them: order 1..8, below 0..100, tol > 0. */
  const LIM = { order: [1, 8], below: [0, 100] };
  /** @param {any} fo */
  const is = fo => !!fo && fo.mode === "poly";
  /** The saved fields of a state, each one brought into its range. @param {any} f */
  const fields = f => ({
    order: Math.round(Math.min(LIM.order[1], Math.max(LIM.order[0], +f.order || DEF.order))),
    below: Math.min(LIM.below[1], Math.max(LIM.below[0], Number.isFinite(+f.below) && f.below != null ? +f.below : DEF.below)),
    tol: +f.tol > 0 ? +f.tol : DEF.tol, ...(f.show ? { show: true } : {}),
  });
  /** Entry of the «Background» menu. @param {any} o @returns {any[]} */
  function item(o) {
    if (!o.parts || !o.parts.includes("poly")) return [];
    /** @type {any} */ (CIC).poly ??= ICN('<path d="M2 12c3-6 5-6 7-3s4 3 7-3"/><path d="M2 15.5h14" stroke-width="2.2"/><path d="M5 14v3M13 14v3"/>');
    return [["poly", "poly", I18N.t("corr.poly"), I18N.t("corr.poly.desc")]];
  }
  /** Switches the background to the polynomial one, keeping the fields of an earlier choice. @param {any} p */
  function on(p) {
    pushFields(p, "history.background"); p.fondo = { ...p.fondo, mode: "poly", ...fields(p.fondo), ib: null };
  }
  /** One field changed: one undo step, then redraw. @param {any} p @param {string} k @param {number} v */
  function set(p, k, v) { pushFields(p, "history.background"); p.fondo = { ...p.fondo, ...fields({ ...p.fondo, [k]: v }) }; draw(p); uiSave(); }
  /** Number input of the chip; data-num makes the field refuse a value out of range with a message (campi.js), so only a valid value reaches the state. @param {string} k @param {number} v @param {string} step @param {string} lo @param {string} hi */
  const num = (k, v, step, lo, hi) => `<input type="number" data-ib="${k}" data-num="${k === "po" ? "i" : k === "pt" ? ">0" : "0:100"}" value="${v}" step="${step}" min="${lo}"${hi ? ` max="${hi}"` : ""} style="width:${k === "pt" ? 6.4 : 4.6}em">`;
  /** The chip above the plot: sentence, three fields, «show fit», remove. @param {any} p @param {HTMLElement} h where the chip goes (command bar of the panel) */
  function mount(p, h) {
    const fo = p.fondo, t = (/** @type {string} */ k) => I18N.t(k), lab = (/** @type {string} */ tk, /** @type {string} */ x) => `<label title="${EH(t(tk))}">${x}</label>`;
    const chip = document.createElement("span"); chip.className = "ibk ibkp"; chip.setAttribute("role", "group"); chip.setAttribute("aria-label", t("fondo.poly.aria"));
    chip.innerHTML = `${t("fondo.poly.chip")} ` + lab("fondo.poly.order.title", `${t("fondo.poly.order")} ${num("po", fo.order, "1", String(LIM.order[0]), String(LIM.order[1]))}`) + " "
      + lab("fondo.poly.below.title", `${num("pb", fo.below, "1", String(LIM.below[0]), String(LIM.below[1]))} ${t("fondo.poly.below")}`) + " "
      + lab("fondo.poly.tol.title", `${t("fondo.poly.tol")} ${num("pt", fo.tol, "any", "0", "")}`) + " "
      + lab("fondo.poly.show.title", `<input type="checkbox" data-ib="ps" ${fo.show ? "checked" : ""}> ${t("fondo.poly.show")}`)
      + ` <button type="button" data-ib="off" title="${EH(t("ibk.off.title"))}">${t("ibk.off")}</button>`;
    const q = (/** @type {string} */ o) => /** @type {HTMLInputElement} */ (chip.querySelector(`[data-ib=${o}]`));
    q("po").onchange = e => set(p, "order", +(/** @type {HTMLInputElement} */ (e.target)).value);
    q("pb").onchange = e => set(p, "below", +(/** @type {HTMLInputElement} */ (e.target)).value);
    q("pt").onchange = e => set(p, "tol", +(/** @type {HTMLInputElement} */ (e.target)).value);
    q("ps").onchange = e => { pushFields(p, "history.background"); p.fondo = { ...fo, show: (/** @type {HTMLInputElement} */ (e.target)).checked }; draw(p); uiSave(); };
    q("off").onclick = () => setFondo(p, "");
    h.querySelector(".ibk")?.remove(); h.appendChild(chip);
  }
  /** The fitted line over the raw trace (only with «show fit»): dashed, in the colour of the trace. @param {CanvasRenderingContext2D} g @param {any[]} sr @param {(t: number) => number} X @param {(v: number) => number} Y @param {(s: any, v: number) => number} U @param {number} x0 @param {number} x1 */
  function drawFit(g, sr, X, Y, U, x0, x1) {
    for (const s of sr) {
      if (!s.fit) continue;
      g.save(); g.strokeStyle = s.color; g.lineWidth = 1.6 * lwk(); g.setLineDash([6, 4]); g.beginPath(); let up = false;
      const step = Math.max(1, Math.floor(s.x.length / 2000));   // one vertex per pixel column is enough for a smooth curve
      for (let i = 0; i < s.x.length; i += step) {
        if (s.x[i] < x0 || s.x[i] > x1) continue;
        const px = X(s.x[i]), py = Y(U(s, s.fit[i])); if (up) g.lineTo(px, py); else { g.moveTo(px, py); up = true; }
      }
      g.stroke(); g.restore();
    }
  }
  return { is, item, on, set, mount, drawFit, fields, DEF };
})();
