// @ts-strict
"use strict";
// Smoothing window of a chromatogram panel: p.smooth is false, true (3 points) or 5. The kernel is the engine's (mzlab_core::peak1d::smooth, the `--smooth 3|5` of
// `mzlab-cli trace xic`): 1-2-1 or 1-4-6-4-1, the edges keep the weight of the points they have. «Smoothing window ›» of the panel menu picks 3 or 5 and switches smoothing on.
const SMOOTHPTS = (() => {
  const W = /** @type {Record<number, number[]>} */ ({ 3: [1, 2, 1], 5: [1, 4, 6, 4, 1] });
  const cache = /** @type {Record<number, WeakMap<number[], number[]>>} */ ({ 3: new WeakMap(), 5: new WeakMap() });
  const points = (/** @type {Bag} */ p) => (p.smooth === 5 ? 5 : 3);
  const kernel = (/** @type {number[]} */ y, /** @type {number} */ k) => {
    const w = W[k], h = w.length >> 1, n = y.length; if (n < k) return y;
    return y.map((_, i) => { let a = 0, d = 0; for (let j = 0; j < w.length; j++) { const q = i + j - h; if (q >= 0 && q < n) { a += w[j] * y[q]; d += w[j]; } } return a / d; });
  };
  /** the smoothed copy of a trace, once per array and window @param {Bag} p @param {number[]} y */
  const apply = (p, y) => { const k = points(p), m = cache[k]; let r = m.get(y); if (!r) { r = kernel(y, k); m.set(y, r); } return r; };
  if (typeof AZIONI !== "undefined") AZIONI.register({ id: "panel.smoothN", group: "view", scope: "panel", views: ["chrom", "xic", "mrm"], iconKey: "filter", order: 5,
    name: () => I18N.t("ctx.panel.smoothN"),
    submenu: (/** @type {Bag} */ c) => [3, 5].map(k => ({ name: I18N.t("ctx.panel.smoothN.k", { k }), aria: I18N.t("ctx.panel.smoothN.k", { k }), check: !!c.p.smooth && points(c.p) === k,
      run: () => { const p = c.p; pushFields(p, "history.smooth"); p.smooth = k === 3 ? true : 5; AZIONI.refresh(c); draw(p); uiSave(); } })) });
  return { apply, points };
})();
