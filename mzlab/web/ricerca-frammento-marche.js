// @ts-strict
"use strict";
// The matches of the fragment search (ricerca-frammento.js) on the page: a tick at the foot of each chromatogram of the file searched for every matching
// scan, whatever the rows kept, and dotted lines at the matched ions of the spectrum opened from a row. Drawn by grafici.js and picchi.js, export included.

const RICMARCHE = (() => {
  const nameOf = (/** @type {any} */ f) => String(f.name || f.file || "").split("#")[0];
  /** @type {Map<string, number[]>} the retention times of every match by file name (not capped by the rows kept) */
  const marks = new Map();

  /** Marks every match of the newest search on the chromatograms of its files; an older answer that comes late is dropped. @param {boolean} current @param {Map<string, number[]>} found */
  function set(current, found) {
    if (!current) return;
    marks.clear(); for (const [k, v] of found) marks.set(k, v);
    if (typeof redrawAll === "function") redrawAll();
  }

  /** Ticks at the foot of the plot, one per matching scan, on a chromatogram of the file searched.
   * @param {any} p @param {CanvasRenderingContext2D} g @param {any[]} sr @param {{ X: (v: number) => number, x0: number, x1: number, H: number }} c */
  function draw(p, g, sr, c) {
    if (!marks.size || !sr.length || p.type === "spec" || p.type === "map") return;
    const rts = new Set(); for (const s of sr) { const f = E.files[s.k]; const m = f && marks.get(nameOf(f)); if (m) for (const t of m) rts.add(t); }
    if (!rts.size) return;
    const y1 = c.H - M.b, y0 = y1 - 9;
    g.save(); g.strokeStyle = ecss("--accent"); g.lineWidth = 1.5; g.globalAlpha = .85; g.beginPath();
    for (const t of rts) if (t >= c.x0 && t <= c.x1) { const x = Math.round(c.X(t)) + .5; g.moveTo(x, y0); g.lineTo(x, y1); }
    g.stroke(); g.restore();
  }

  /** Dotted lines at the matched ions of the scan opened from the search. @param {any} p @param {CanvasRenderingContext2D} g @param {(v: number) => number} X @param {number} x0 @param {number} x1 @param {number} y0 @param {number} y1 */
  function drawSpec(p, g, X, x0, x1, y0, y1) {
    if (!Array.isArray(p.fragMz)) return;
    g.save(); g.strokeStyle = ecss("--accent"); g.lineWidth = 1; g.setLineDash([2, 3]); g.beginPath();
    for (const m of p.fragMz) if (m >= x0 && m <= x1) { const x = Math.round(X(m)) + .5; g.moveTo(x, y0); g.lineTo(x, y1); }
    g.stroke(); g.restore();
  }
  return { set, draw, drawSpec };
})();
window.RICMARCHE = RICMARCHE;
