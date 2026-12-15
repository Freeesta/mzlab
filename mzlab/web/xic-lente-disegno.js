// @ts-check
// @ts-strict
"use strict";
// Drawing of the small XIC of the lens (xic-lente.js), the parts that do not touch the page (classic script; node loads it for the axis test).
//   ticks(x0, x1)      round, equidistant, equally-decimal tick values for an RT axis (at least 4 when the range allows it)
// XICPIECES: the pieces both drawings share.
//   axis(g, X, x0, x1, o) the RT axis ticks and numbers; trace(g, t, X, Y, base, pw, color) the measured trace, a thin line (every pixel column keeps its highest and lowest point);
//   apexLabel(...) the number on an apex; XICCANDS.cands(g, t, cs, X, Y, color) the faint tint and baseline of the peaks a real elution supports (trace-candidates/1 of the engine)
//   draw(g, w, h, t, o) all of them for the lens; the small XIC under the 2D map (mappa.js) draws with the same axis, trace, cands and apexLabel.
//   A lone spike, a bump of one or two scans or a speck too small to see stays a line: no tint, no label (#4766).
/** @typedef {{ apex: number, from: number, to: number, base: number[], height: number, sn: number | null, scans: number, points: number }} Cand a candidate of trace-candidates/1 */
const XICPIECES = (() => {
  const STEPS = [100, 50, 20, 10, 5, 2, 1, 0.5, 0.2, 0.1, 0.05, 0.02, 0.01, 0.005, 0.002, 0.001];
  /** The multiples of the largest round step that leaves at least 4 ticks inside [x0, x1] (the finest step if none does).
   * @param {number} x0 @param {number} x1 @returns {{ vals: number[], dec: number }} */
  function ticks(x0, x1) {
    let best = STEPS[STEPS.length - 1], vals = /** @type {number[]} */ ([]);
    const at = (/** @type {number} */ st) => { const o = []; for (let k = Math.ceil(x0 / st - 1e-9); k * st <= x1 + 1e-9; k++) o.push(+(k * st).toFixed(6)); return o; };
    for (const st of STEPS) { const v = at(st); if (v.length >= 4) { best = st; vals = v; break; } }
    if (!vals.length) vals = at(best);
    const dec = best >= 1 ? 0 : Math.min(3, Math.ceil(-Math.log10(best) - 1e-9));
    return { vals, dec };
  }
  /** The points to draw for `pw` pixel columns: first, lowest, highest and last of each column, in data order (no apex is lost).
   * @param {{ rt: number[], y: number[] }} t @param {number} pw @returns {number[]} */
  function columns(t, pw) {
    const n = t.rt.length, x0 = t.rt[0], span = t.rt[n - 1] - x0 || 1, out = [];
    let c = -1, f = 0, lo = 0, hi = 0;
    const flush = (/** @type {number} */ l) => { for (const i of [...new Set([f, lo, hi, l])].sort((u, v) => u - v)) out.push(i); };
    for (let i = 0; i < n; i++) {
      const k = Math.min(pw - 1, Math.floor((t.rt[i] - x0) / span * (pw - 1)));
      if (k !== c) { if (c >= 0) flush(i - 1); c = k; f = lo = hi = i; }
      else { if (t.y[i] < t.y[lo]) lo = i; if (t.y[i] > t.y[hi]) hi = i; }
    }
    if (c >= 0) flush(n - 1);
    return out;
  }
  /** @param {{ y: number[] }} t first maximum */
  const apex = t => { let b = 0; for (let i = 1; i < t.y.length; i++) if (t.y[i] > t.y[b]) b = i; return b; };
  /** Round equidistant RT ticks on the line y = o.base, numbers at o.labelY kept between o.lo and o.hi; returns the tick x positions.
   * @param {CanvasRenderingContext2D} g @param {(v: number) => number} X @param {number} x0 @param {number} x1 @param {{ base: number, labelY: number, lo: number, hi: number, color: string, font: string }} o */
  function axis(g, X, x0, x1, o) {
    const tk = ticks(x0, x1), tx = [];
    g.fillStyle = o.color; g.strokeStyle = o.color; g.font = o.font; g.textAlign = "left";
    for (const v of tk.vals) {
      const x = Math.round(X(v)) + .5, s = v.toFixed(tk.dec), tw = g.measureText(s).width;
      g.beginPath(); g.moveTo(x, o.base); g.lineTo(x, o.base + 3); g.stroke();
      g.fillText(s, Math.max(o.lo, Math.min(x - tw / 2, o.hi - tw)), o.labelY); tx.push(x);
    }
    return tx;
  }
  /** The measured trace over `pw` pixel columns, a 1 px line under the current globalAlpha; returns the points drawn.
   * @param {CanvasRenderingContext2D} g @param {{ rt: number[], y: number[] }} t @param {(v: number) => number} X @param {(v: number) => number} Y @param {number} _base @param {number} pw @param {string} color @param {number[]} [dash] */
  function trace(g, t, X, Y, _base, pw, color, dash) {
    const idx = columns(t, Math.max(2, Math.round(pw)));
    g.strokeStyle = color; g.lineWidth = 1; g.lineJoin = "round"; if (dash) g.setLineDash(dash); g.beginPath();
    idx.forEach((i, k) => { if (k) g.lineTo(X(t.rt[i]), Y(t.y[i])); else g.moveTo(X(t.rt[i]), Y(t.y[i])); });
    g.stroke(); if (dash) g.setLineDash([]);
    return idx;
  }
  /** The RT `rt` of an apex (one decimal) above it, kept between lo and hi and below the top row. @param {CanvasRenderingContext2D} g @param {number} rt @param {number} ax @param {number} ay @param {number} lo @param {number} hi @param {string} ink */
  function apexLabel(g, rt, ax, ay, lo, hi, ink) {
    const s = rt.toFixed(1), tw = g.measureText(s).width;
    g.fillStyle = ink; g.textAlign = "left"; g.fillText(s, Math.max(lo, Math.min(ax - tw / 2, hi - tw)), Math.max(9, ay - 3));
  }
  return { ticks, columns, apex, axis, trace, apexLabel };
})();
// XICCANDS: the peaks a real elution supports (#4766), shared by the lens and the map. of(t, done) asks the engine once per trace object (QUALITA.candidates with the
// click guard PK of picchi.js) and calls done when the answer comes, so the caller redraws only if it still shows t; never called from a pointer handler.
const XICCANDS = (() => {
  const MIN_FRAC = .05;
  /** The candidate whose stretch holds the time `at` (the line of the scan), else null: a cursor on background inherits no peak.
   * @param {Cand[] | null | undefined} cs @param {number | null | undefined} at @returns {Cand | null} */
  const under = (cs, at) => (at == null || !cs ? null : cs.find(c => at >= c.from && at <= c.to) || null);
  /** The candidate worth the apex label: the one under the scan, else the tallest. @param {Cand[] | null | undefined} cs @param {number | null | undefined} at */
  const labelled = (cs, at) => under(cs, at) || (cs && cs.length ? cs.reduce((a, c) => (c.height > a.height ? c : a)) : null);
  /** Each candidate in view as a quiet integration, like the areas of the XIC panel: a faint tint under the trace, down to the line between its two edges (its baseline,
   * not zero), and that baseline as a thin line. The measured trace is not drawn over: it stays the plain thin line. Times, not indices, so a slice of the trace draws the same. Returns the candidates drawn.
   * @param {CanvasRenderingContext2D} g @param {{ rt: number[], y: number[] }} t @param {Cand[] | null | undefined} cs @param {(v: number) => number} X @param {(v: number) => number} Y @param {string} color */
  function cands(g, t, cs, X, Y, color) {
    const out = [];
    for (const c of cs || []) {
      const pts = []; for (let i = 0; i < t.rt.length; i++) if (t.rt[i] >= c.from && t.rt[i] <= c.to) pts.push(i);
      if (pts.length < 2) continue;
      const bl = (/** @type {number} */ r) => c.base[0] + (c.base[1] - c.base[0]) * (c.to > c.from ? (r - c.from) / (c.to - c.from) : 0);
      const r0 = t.rt[pts[0]], r1 = t.rt[pts[pts.length - 1]];
      g.beginPath(); g.moveTo(X(r0), Y(bl(r0)));
      for (const i of pts) g.lineTo(X(t.rt[i]), Y(Math.max(t.y[i], bl(t.rt[i]))));
      g.lineTo(X(r1), Y(bl(r1))); g.closePath();
      const al = g.globalAlpha; g.globalAlpha = al * .22; g.fillStyle = color; g.fill();
      g.globalAlpha = al * .8; g.strokeStyle = color; g.lineWidth = 1; g.beginPath(); g.moveTo(X(r0), Y(bl(r0))); g.lineTo(X(r1), Y(bl(r1))); g.stroke();
      g.globalAlpha = al; out.push(c);
    }
    return out;
  }
  /** @type {WeakMap<object, any>} */
  const ASKED = new WeakMap(), PENDING = {}, NONE = { state: "none", candidates: [] };
  /** trace-candidates/1 of `t` once known (NONE without the engine), null while asked; the first call asks. @param {{ rt: number[], y: number[] }} t @param {() => void} done */
  function of(t, done) {
    const c = ASKED.get(t); if (c !== undefined) return c === PENDING ? null : c;
    const Q = /** @type {any} */ (window).QUALITA; if (!Q) { ASKED.set(t, NONE); return NONE; }
    ASKED.set(t, PENDING);
    Q.candidates(t.rt, t.y, PK.minSn, PK.minPts).then((/** @type {any} */ r) => { ASKED.set(t, r || NONE); done(); }, () => ASKED.set(t, NONE));
    return null;
  }
  /** The candidates of an answer that judged the trace `t`, else null (a line only). A candidate under MIN_FRAC of the highest point of `t` (the part of the trace in view) is a speck of a few pixels: left out here,
   * so the label, the window, the screen-reader text and the drawing all use the same set. @param {any} c @param {{ y: number[] }} t */
  const list = (c, t) => {
    if (!c || c.state !== "ok") return null;
    let ym = 0; for (const v of t.y) if (v > ym) ym = v;
    return c.candidates.filter((/** @type {Cand} */ k) => k.height >= MIN_FRAC * ym);
  };
  return { under, labelled, cands, of, list, peek: (/** @type {object} */ t) => { const c = ASKED.get(t); return c === PENDING ? null : c || null; } };
})();
const XICDRAW = (() => {
  const { ticks, columns, apex, axis, trace, apexLabel } = XICPIECES, { under, labelled, cands } = XICCANDS;
  /** The part of a trace with rt inside [x0, x1]. @param {{ rt: number[], y: number[] }} t @param {number} x0 @param {number} x1 */
  function windowOf(t, x0, x1) {
    const v = { rt: /** @type {number[]} */ ([]), y: /** @type {number[]} */ ([]) };
    for (let i = 0; i < t.rt.length; i++) if (t.rt[i] >= x0 && t.rt[i] <= x1) { v.rt.push(t.rt[i]); v.y.push(t.y[i]); }
    return v;
  }
  /** The RT window around the apex of a trace: 8 widths of the peak (at 10 % of its height) on each side, never less than 1 min in total, and always wide enough
   * to hold the scan marker `scan` (so a small second peak or plain background stays comparable with the line of the scan);
   * null when there is no clear peak or the window would be the whole run. @param {{ rt: number[], y: number[] }} t @param {number} b @param {number | null} [scan] */
  function peakWindow(t, b, scan) {
    const n = t.rt.length, top = t.y[b]; if (n < 3 || !(top > 0)) return null;
    let l = b, r = b; while (l > 0 && t.y[l - 1] >= top * .1) l--; while (r < n - 1 && t.y[r + 1] >= top * .1) r++;
    const half = Math.max(8 * (t.rt[r] - t.rt[l]), 0.5);      // 0.3 showed a narrow peak without its baseline (owner, 14 Dec)
    let x0 = t.rt[b] - half, x1 = t.rt[b] + half;
    if (scan != null) { const pad = half / 4; x0 = Math.min(x0, scan - pad); x1 = Math.max(x1, scan + pad); }
    return x0 <= t.rt[0] && x1 >= t.rt[n - 1] ? null : [Math.max(x0, t.rt[0]), Math.min(x1, t.rt[n - 1])];
  }
  /** @param {number} v the intensity as «1.2E5» */
  const sci = v => v >= 1000 ? v.toExponential(1).replace("e+", "E") : String(Math.round(v * 10) / 10);
  /** max: the word before the top of the scale ("Max"), empty = none; cands: the candidates of the whole trace (null: not known yet, or a trace no method judges: a line only);
   * note: one short line of evidence under the title (pinned or focused lens only: the plot gives it 12 px, a hover keeps the full plot).
   * @typedef {{ line: string, ink: string, muted: string, accent: string, scanRt?: number | null, label?: boolean, win?: number[] | null, title?: string, max?: string, cands?: Cand[] | null, note?: string }} Look */
  /**
   * @param {CanvasRenderingContext2D} g (already scaled to css px) @param {number} w @param {number} h css size
   * @param {{ rt: number[], y: number[] }} t @param {Look} o
   * @returns {{ x0: number, y0: number, x1: number, y1: number, tx: number[], ax: number, ay: number, pick: Cand | null } | null} the plot box (x0..x1 × y0..y1), the tick x positions,
   * the labelled apex (the highest point when no candidate) and the labelled candidate
   */
  function draw(g, w, h, t, o) {
    const L = 6, R = 6, Tp = o.title ? (o.note ? 38 : 26) : 12, Bt = 14, pw = w - L - R, ph = h - Tp - Bt, base = Tp + ph;
    if (o.win) t = windowOf(t, o.win[0], o.win[1]);
    const n = t.rt.length;
    g.clearRect(0, 0, w, h); g.font = "10px sans-serif"; g.textBaseline = "alphabetic";
    let ym = 0; for (let i = 0; i < n; i++) if (t.y[i] > ym) ym = t.y[i];
    const nl = o.max && ym > 0 ? o.max + " " + sci(ym) : "";
    if (o.title) {      // ion · Max on one row (a second row hit the apex label); the ion is cut before the corner button
      g.textAlign = "left"; g.font = "9px sans-serif";
      let tail = nl ? " \u00b7 " + nl : "", tw = g.measureText(tail).width; g.font = "10px sans-serif";
      const cut = (/** @type {number} */ room) => { let s = o.title || ""; while (s.length > 3 && g.measureText(s).width > room) s = s.slice(0, -2); return s; };
      let s = cut(w - L - 26 - tw);
      if (tail && s !== o.title && s.length < 15) { tail = ""; s = cut(w - L - 26); }   // too narrow: the ion range ("m/z 228.8–229.3", 15 characters) wins over Max
      if (s !== o.title) s = s.trimEnd() + "\u2026";
      g.fillStyle = o.ink; g.fillText(s, L, 12);
      if (tail) { const sx = L + g.measureText(s).width; g.font = "9px sans-serif"; g.fillStyle = o.muted; g.fillText(tail, sx, 12); g.font = "10px sans-serif"; }
    }
    g.strokeStyle = o.line; g.lineWidth = 1; g.beginPath(); g.moveTo(L, base + .5); g.lineTo(L + pw, base + .5); g.stroke();
    if (!n) return null;
    const x0 = o.win ? o.win[0] : t.rt[0], x1 = o.win ? o.win[1] : t.rt[n - 1], span = x1 - x0 || 1;
    const X = (/** @type {number} */ v) => L + (v - x0) / span * pw, Y = (/** @type {number} */ v) => base - (ym > 0 ? v / ym : 0) * ph;
    // axis: round equidistant values, the first and the last kept inside the box
    const tx = axis(g, X, x0, x1, { base, labelY: h - 2, lo: 1, hi: w - 1, color: o.muted, font: "9px sans-serif" });
    g.font = "10px sans-serif";
    if (o.scanRt != null && o.scanRt >= x0 && o.scanRt <= x1) {
      g.save(); g.strokeStyle = o.muted; g.setLineDash([3, 3]); g.beginPath(); g.moveTo(X(o.scanRt), Tp); g.lineTo(X(o.scanRt), base); g.stroke(); g.restore();
    }
    trace(g, t, X, Y, base, pw, o.ink);
    const shown = cands(g, t, o.cands, X, Y, o.accent);
    if (nl && !o.title) { g.fillStyle = o.muted; g.textAlign = "left"; g.font = "9px sans-serif"; g.fillText(nl, L, 9); g.font = "10px sans-serif"; }
    if (o.note && o.title) { g.fillStyle = o.muted; g.textAlign = "left"; g.font = "9px sans-serif"; g.fillText(o.note, L, 25, pw); g.font = "10px sans-serif"; }
    const pick = labelled(shown, o.scanRt);
    let b = apex(t); if (pick) { b = 0; for (let i = 1; i < n; i++) if (Math.abs(t.rt[i] - pick.apex) < Math.abs(t.rt[b] - pick.apex)) b = i; }
    const ax = X(t.rt[b]), ay = Y(t.y[b]);
    if (o.label && pick) apexLabel(g, pick.apex, ax, ay, L, L + pw, o.ink);
    return { x0: L, y0: Tp, x1: L + pw, y1: base, tx, ax, ay, pick };
  }
  return { ticks, columns, apex, under, labelled, axis, trace, cands, apexLabel, draw, slice: windowOf, peakWindow };
})();
