// @ts-check
// «Amplify region…» of a spectrum (Xcalibur's Display > Amplify): the bars and the profile line inside a stretch of m/z are drawn N times taller, with «×N»
// over the stretch. Display only: the numbers of the hover box, the peak labels, the data export and every calculation keep the measured intensities;
// the PNG/SVG carries the drawing and its description names each stretch. State `p.amp = [{a, b, k}]` (saved with the panel, one undo step: spec.amplify).
// ES module, loaded after start-up with the panel menu (azioni-barra.js) and by drawSpec (picchi.js) for a panel restored with stretches; window.AMPLI.
const AMPLI = (() => {
  const T = I18N.t.bind(I18N), FACTORS = [2, 5, 10, 20];
  /** @typedef {{ a: number, b: number, k: number }} Stretch */
  /** @param {any} p @returns {Stretch[]} */
  const list = p => (p && p.type === "spec" && Array.isArray(p.amp) ? p.amp : []);
  /** factor at one m/z: the largest of the stretches that hold it, 1 outside @param {any} p @param {number} m */
  const k = (p, m) => { let f = 1; for (const s of list(p)) if (m >= s.a && m <= s.b && s.k > f) f = s.k; return f; };
  /** the intensities as drawn @param {any} p @param {number[]} mz @param {number[]} y */
  const scaled = (p, mz, y) => y.map((v, i) => v * k(p, mz[i]));
  /** one spectrum of drawSpec with its drawn heights (a copy; the measured one is untouched) @param {any} p @param {any} x */
  const view = (p, x) => {
    if (!list(p).length || x.d.diff) return x;
    const d = { ...x.d, y: scaled(p, x.d.mz, x.d.y) };
    if (d.pmz && d.py) d.py = scaled(p, d.pmz, d.py);
    return { ...x, d };
  };
  /** the text of the stretches, for the image description and the read-out @param {any} p */
  const text = p => list(p).map(s => T("amp.desc", { a: +s.a.toFixed(2), b: +s.b.toFixed(2), k: s.k })).join("; ");
  /** «×N» over each stretch in view, a thin bracket under it; while a stretch is being chosen, the instruction at the top @param {any} p @param {CanvasRenderingContext2D} g @param {(v: number) => number} X @param {number} x0 @param {number} x1 */
  const marks = (p, g, X, x0, x1) => {
    g.save(); g.font = fpx(12, "bold "); g.textAlign = "center"; g.lineWidth = 1;
    for (const s of list(p)) {
      const a = Math.max(s.a, x0), b = Math.min(s.b, x1); if (b <= a) continue;
      const xa = X(a), xb = X(b), y = M.t + 4, t = "×" + s.k;
      g.strokeStyle = g.fillStyle = ecss("--accent"); g.beginPath(); g.moveTo(xa, y + 4); g.lineTo(xa, y); g.lineTo(xb, y); g.lineTo(xb, y + 4); g.stroke();
      g.lineJoin = "round"; g.lineWidth = 3; g.strokeStyle = ecss("--panel"); g.strokeText(t, (xa + xb) / 2, y + 16); g.fillText(t, (xa + xb) / 2, y + 16); g.lineWidth = 1;
    }
    if (p._ampPick && !p._exp) { g.font = fpx(12); g.textAlign = "left"; g.fillStyle = ecss("--muted"); g.fillText(T("amp.pick", { k: p._ampPick }), M.l + 8, M.t + 14); }
    g.restore();
  };
  /** @param {any} p @param {Stretch[] | null} v */
  const set = (p, v) => { COMMANDS.run("spec.amplify", p, () => { p.amp = v && v.length ? v : null; }); p._ampPick = 0; draw(p); uiSave(); AZIONI.refresh({ view: p.type, p }); };
  /** one more stretch @param {any} p @param {number} a @param {number} b @param {number} f */
  const add = (p, a, b, f) => { if (!(b > a) || !(f > 0)) return; set(p, [...list(p), { a, b, k: f }]); };
  /** the stretch dragged on the spectrum while a factor is waiting (eventi.js, instead of the zoom) @param {any} p @param {number} a @param {number} b */
  const picked = (p, a, b) => { const f = p._ampPick; p._ampPick = 0; add(p, a, b, f); };
  /** a stretch typed as «300-600» (keyboard path): the middle third of the view is offered @param {any} p @param {number} f */
  const typed = async (p, f) => {
    const a = p._a, w = a ? (a.x1 - a.x0) / 3 : 0, def = a ? `${(a.x0 + w).toFixed(1)}-${(a.x1 - w).toFixed(1)}` : "";
    const v = await ask(T("amp.range"), def); if (!v) return;
    const m = /^\s*([\d.]+)\s*[-–]\s*([\d.]+)\s*$/.exec(v); if (!m) { info(T("amp.range.bad", { v: v.slice(0, 40) })); return; }
    add(p, Math.min(+m[1], +m[2]), Math.max(+m[1], +m[2]), f);
  };
  /** after the factor: a drag on the spectrum chooses the stretch (the keyboard types it) @param {any} c @param {number} f */
  const arm = (c, f) => { if (c.e && c.e.kbd) { typed(c.p, f); return; } c.p._ampPick = f; draw(c.p); };
  /** @param {any} c */
  const custom = async c => { const v = await ask(T("amp.custom.ask"), "50"); const f = v ? +v.replace(",", ".") : NaN; if (f > 0 && f <= 1e6) arm(c, f); else if (v) info(T("amp.custom.bad", { v: v.slice(0, 20) })); };
  /** @param {any} c */
  const factors = c => { const e = c.e || {}; setTimeout(() => menu(/** @type {any} */ ({ preventDefault() {}, stopPropagation() {}, clientX: e.clientX || 0, clientY: e.clientY || 0, kbd: !!e.kbd }), [
    ...FACTORS.map(f => ({ label: "×" + f, tip: T("amp.factor.tip", { k: f }), fn: () => arm(c, f) })), { label: T("amp.custom"), tip: T("amp.custom.tip"), fn: () => custom(c) }]), 0); };
  COMMANDS.handler("spec.amplify", { read: p => JSON.stringify(p.amp || null), apply: (p, snap) => { p.amp = JSON.parse(snap); } });
  /** @param {any} o */
  const reg = o => AZIONI.register({ views: ["spec"], group: "view", scope: "panel", ...o });
  reg({ id: "spec.amplify", order: 1, visible: (/** @type {any} */ c) => !c.a || !c.a.uvd, name: () => T("ctx.spec.amp"), tip: () => T("ctx.spec.amp.tip"), run: factors });
  reg({ id: "spec.amplifyOff", order: 2, available: (/** @type {any} */ c) => list(c.p).length > 0 || !!c.p._ampPick, name: () => T("ctx.spec.ampOff"), run: (/** @type {any} */ c) => { if (!list(c.p).length) { c.p._ampPick = 0; draw(c.p); } else set(c.p, null); } });
  // Esc while a stretch is being chosen: no stretch, the drag zooms again
  ESC.registra({ id: "amplifica", prio: 31, aperto: () => !!E.active && !!E.active._ampPick, chiudi: () => { const p = E.active; p._ampPick = 0; draw(p); } });
  return { k, view, marks, text, picked, add };
})();
/** @type {any} */ (window).AMPLI = AMPLI;
export { AMPLI };
