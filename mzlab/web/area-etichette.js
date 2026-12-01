// @ts-nocheck
// The «A = …» label of an integration on a chromatogram, drawn above its apex (click to copy, tip on hover). A window split at its valleys gets one label
// per part, from the engine's table rows (MANINT.parts). Labels never overlap: they are placed once the integrations are drawn (`flush`), the selected one first,
// each on the first free row above or below its apex; one that finds no free row is left out (its value is in the table) unless it is the selected one. With several traces
// overlaid, only the selected and the hovered (`p.ihov`: plot pointer or table row) integration is labelled, in the colour of its trace; on one trace the others are drawn where a row is free (every value is in the table).
// Classic script, loaded by grafici.js with the first integration.
const AREALBL = (() => {
  /** @param {any} p @param {CanvasRenderingContext2D} g @param {(t: number) => number} X @param {(v: number) => number} Y @param {(s: any, v: number) => number} U @param {any} s @param {any} it @param {any} r the window as measured by the page @param {any[]} sr */
  function draw(p, g, X, Y, U, s, it, r, sr) { (p._a.pend = p._a.pend || []).push([p, g, X, Y, U, s, it, r, sr]); }
  function flush(p, g) {
    if (!p._hv && p.cv) { p._hv = 1; p.cv.addEventListener("mousemove", e => { if (!e.buttons && p._a) { const b = p.cv.getBoundingClientRect(); over(p, xOf(p, e.clientX - b.left), e.clientY - b.top); } }); p.cv.addEventListener("mouseleave", () => hov(p, null)); }   // once per panel, lazily
    const q = p._a.pend || []; p._a.pend = null; const rk = a => (a[6].id === p.isel ? 2 : 0) + (a[6].id === p.ihov ? 1 : 0); q.sort((u, v) => rk(v) - rk(u)).forEach(a => place(...a));
  }
  function place(p, g, X, Y, U, s, it, r, sr) {
    // a window split at its valleys labels each part (the engine's rows, MANINT.parts); until they arrive, or without splits, the window has the one label
    const parts = it.splits && !it.fol && !it.none && window.MANINT ? MANINT.parts(it) : null, many = sr.length > 1, A = p._a, lbls = A.lbls = A.lbls || [];
    if (many && it.id !== p.isel && it.id !== p.ihov) return;                  // overlaid traces: only the selected and the hovered integration are labelled (owner decision)
    for (const q of parts || [{ rt: r.rt, area: r.area, height: r.height, wait: r.wait }]) {
      const top = Y(U(s, s.ys[nearIdx(s.x, q.rt)])), y0 = Math.max(M.t + 28, top - 20);                   // clearly above the apex, never on the peak
      const lab = "A = " + (it.none ? "—" : q.wait && !Number.isFinite(q.area) ? "…" : I18N.sciE(q.area));   // overlaid files: the colour of the text is the file's, its name is in the hover text
      g.font = fpx(13, "bold "); g.textAlign = "center"; g.lineJoin = "round";
      const lw = g.measureText(lab).width, bw = lw + 6, bh = 5 + 13 * fz(), step = bh + 1, ax = X(q.rt);
      const cx = Math.max(M.l + bw / 2, Math.min(A.W - M.r - bw / 2, ax)), bx = cx - bw / 2;                // inside the plot at any zoom
      const free = (/** @type {number} */ y) => y - 2 - 13 * fz() >= M.t && !lbls.some((/** @type {any} */ o) => o.int && bx < o.x + o.w && o.x < bx + bw && y - 2 - 13 * fz() < o.y + o.h && o.y < y - 2 - 13 * fz() + bh);
      let ay = y0; for (let k = 1; k <= 60 && !free(ay); k++) ay = y0 - Math.ceil(k / 2) * step * (k % 2 ? 1 : -1);   // a free row: above first, then below
      if (!free(ay)) { if (it.id !== p.isel) continue; ay = y0; }
      if (Math.abs(ay - y0) > 1 || Math.abs(cx - ax) > 1) { g.strokeStyle = s.color; g.lineWidth = 1; g.beginPath(); g.moveTo(cx, ay + 3); g.lineTo(ax, top - 2); g.stroke(); }   // a thin leader to its apex
      g.lineWidth = 4; g.strokeStyle = ecss("--panel"); g.strokeText(lab, cx, ay); g.fillStyle = many ? s.color : ecss("--ink"); g.fillText(lab, cx, ay); g.lineWidth = 1;
      lbls.push({ x: bx, y: ay - 2 - 13 * fz(), w: bw, h: bh, int: it, text: lab, copy: it.none ? null : I18N.sciE(q.area, 5) }); g.font = fpx(12);
    }
  }
  /** The hovered integration (pointer over its window or its table row): drawn after the selected one; a change redraws the panel. @param {any} p @param {number | null} id */
  function hov(p, id) { if (p.ihov === id || (id == null && p.ihov == null)) return; p.ihov = id; if (typeof drawSoon === "function") drawSoon(p); }
  /** The pointer at time x (and pixel row py) over a window of the panel, on the trace nearest to it when several are overlaid. @param {any} p @param {number} x @param {number} py */
  function over(p, x, py) {
    const s = p.ints && p.ints.length && p._a && p._a.sr && typeof intSeries === "function" ? intSeries(p, x, py) : null, c = (p.ints || []).filter((/** @type {any} */ i) => x >= iLo(i) && x <= iHi(i));
    hov(p, (c.find((/** @type {any} */ i) => s && i.key === s.key) || c[0] || {}).id ?? null);
  }
  return { draw, flush, hov, over };
})();
