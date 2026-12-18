// @ts-check
"use strict";
// The profile a Thermo .raw keeps beside its centroids, for the spectrum of one scan (option "Peaks of a scan" of the Display menu: p.pv).
// The engine gives it with `api/scan?profile=1` (pmz, py); picchi.js draws it as the line it draws for any profile scan. No point is computed here.
// Loaded on first use (picchi.js); window.PROFVIEW.
const PROFVIEW = (() => {
  /** @type {Map<string, Promise<any>>} */ const cache = new Map();
  const get = (/** @type {number} */ k, /** @type {number} */ sid, /** @type {string} */ name) => {
    const key = `${k}|${name}|${sid}`; let q = cache.get(key);
    if (!q) { q = J(`api/scan?k=${k}&sid=${sid}&profile=1`).catch(() => null); cache.set(key, q); if (cache.size > 40) cache.delete(/** @type {string} */ (cache.keys().next().value)); }
    return q;
  };
  /** Gives each one-scan spectrum of `data` its profile points, when the scan has them. @param {any} p @param {any[]} data */
  async function attach(p, data) {
    let any = false, found = false;
    await Promise.all(data.map(async x => {
      if (x.d.pmz || x.d.sid == null || x.d.scans !== 1) return;
      any = true; const j = await get(x.f.k, x.d.sid, x.f.name || "");
      if (j && j.pmz && j.pmz.length) { x.d = { ...x.d, pmz: j.pmz, py: j.py }; found = true; }
    }));
    p._pvNone = any && !found;
  }
  /** The centroids as sticks over the profile line. */
  function sticks(/** @type {CanvasRenderingContext2D} */ g, /** @type {any} */ x, /** @type {(m: number) => number} */ X, /** @type {(v: number) => number} */ Y, /** @type {number} */ x0, /** @type {number} */ x1, /** @type {string} */ color) {
    g.save(); g.strokeStyle = color; g.globalAlpha = 1; g.lineWidth = 1; g.beginPath();
    for (let j = 0; j < x.d.mz.length; j++) { const m = x.d.mz[j]; if (m < x0 || m > x1 || x.d.y[j] <= 0) continue; const px = Math.round(X(m)) + 0.5; g.moveTo(px, Y(0)); g.lineTo(px, Y(x.d.y[j])); }
    g.stroke(); g.restore();
  }
  return { attach, sticks, forget: () => cache.clear() };
})();
window.PROFVIEW = PROFVIEW;
