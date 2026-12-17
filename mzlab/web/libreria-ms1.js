// @ts-strict
// @ts-noany
"use strict";
// Full Scan (MS1) spectrum menu: «Search libraries…» on a peak that has an MS2 scan, straight into the result window of libreria-finestra.js (LIB.whatIs).
// A separate file only to keep libreria.js under its size limit; loaded after it (carica.js).
(() => {
  /** Which m/z labels of the two halves of the mirror get drawn (sets of peak indexes). Priority: base peak, strong matched, other matched, the rest; a label is kept
   * only if its measured text clears the kept ones, the plot edges and the header text, so weaker labels are hidden first. Called at every redraw (zoom, resize). */
  window.mirrorLabels = (/** @type {CanvasRenderingContext2D} */ g, /** @type {Bag} */ e, /** @type {Bag} */ q, /** @type {Bag} */ r, /** @type {Bag} */ common) => {
    const dec = r.prec > 0 && q.hr ? 4 : 2, hq = g.measureText(I18N.t("lib.plot.exp")).width + 12, hl = g.measureText(r.name || I18N.t("lib.plot.lib")).width + 12;
    const side = (/** @type {number[]} */ mz, /** @type {number[]} */ it, /** @type {Set<number>} */ set, /** @type {number} */ dir) => {
      const top = it.reduce((a, b) => (b > a ? b : a), 0), rank = (/** @type {number} */ i) => (it[i] === top ? 0 : set.has(i) && it[i] >= 0.3 ? 1 : set.has(i) ? 2 : 3), kept = /** @type {number[][]} */ ([]), shown = new Set();
      mz.map((_, i) => i).filter(i => it[i] > 0.08).sort((a, b) => rank(a) - rank(b) || it[b] - it[a]).forEach(i => {
        const w = g.measureText(mz[i].toFixed(dec)).width + 6, x = e.X(mz[i]), y = e.mid - dir * it[i] * e.half;
        const hit = dir > 0 ? y - 16 < e.mt + 14 && x - w / 2 < e.ml + hq : y + 16 > e.H - e.mb - 18 && x - w / 2 < e.ml + hl;
        if (hit || x - w / 2 < e.ml - 4 || x + w / 2 > e.W - e.mr + 4 || kept.some(k => x - w / 2 < k[1] && x + w / 2 > k[0])) return;
        kept.push([x - w / 2, x + w / 2]); shown.add(i);
      });
      return shown;
    };
    return [side(q.mz, q.it, common.q, 1), side(r.mz, r.it, common.l, -1)];
  };
// MS1 spectrum: right click on a peak that was fragmented (a flag of the Full Scan) -> the library search of its MS2, one step. Several MS2 of the ion: the one closest in time
// to the spectrum (the nearest precursor within the scan that triggered them); the tooltip says which. An MS2 of the same ion is looked up in the DDA scan list of the file.
/** The MS2 (level 2 only) of the clicked peak, the closest in time to the spectrum; ties by precursor distance. @param {Bag} c */
const ms1Pick = c => {
  try {
    if (c.p.level !== 1 || !c.has || !window.DDA || !c.p._a) return null;
    const f = E.files[c.p.k]; if (!f) return null;
    const D = DDA.ready(f.k); if (!D) { DDA.preload(f.k); return null; }
    const mid = c.p.r0 != null ? (c.p.r0 + c.p.r1) / 2 : null;
    const hit = DDA.ms2For(c.p, c.m, c.p.duo == null || c.p._a.data[0].d.sid == null ? { rt: c.p.r0 != null ? [c.p.r0, c.p.r1] : [Infinity, -Infinity] } : undefined).filter((/** @type {Bag} */ h) => !D.lev || D.lev[h.j] === 2);
    if (!hit.length) return null;
    const rt = (/** @type {Bag} */ h) => (mid != null ? Math.abs(D.rt[h.j] - mid) : 0);
    hit.sort((/** @type {Bag} */ x, /** @type {Bag} */ y) => rt(x) - rt(y) || Math.abs(x.prec - c.m) - Math.abs(y.prec - c.m));
    if (!LIB.isHr(c.p) && !(c.p.duo != null && E.panels.find((/** @type {Bag} */ x) => x.id === c.p.duo && x.el))) return null;      // unit resolution searches through the linked MS2 panel
    return { D, j: hit[0].j, n: hit.length };
  } catch (e) { return null; }
};
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "spec.libMs1", iconKey: "book", group: "ms2", order: 5, views: ["spec"], visible: (/** @type {Bag} */ c) => !!ms1Pick(c), needs: () => "lib",
  name: () => I18N.t("ctx.libSearch"), aria: (/** @type {Bag} */ c) => I18N.t("ctx.libMs1.aria", { mz: c.lab }),
  tip: (/** @type {Bag} */ c) => { const q = ms1Pick(c); return q ? I18N.t(q.n > 1 ? "ctx.libMs1.tipN" : "ctx.libMs1.tip", { rt: q.D.rt[q.j].toFixed(2), n: q.n }) : ""; },
  run: async (/** @type {Bag} */ c) => {
    const q = ms1Pick(c), f = E.files[c.p.k], f2 = f && window.DDA && DDA.ms2Item(f); if (!q || !f2) return;
    const s2 = c.p.duo != null ? E.panels.find((/** @type {Bag} */ x) => x.id === c.p.duo && x.el) : null;
    if (!LIB.isHr(c.p) && s2) {
      const sid = q.D.sid[q.j];
      if (!(await DDA.selectMs2(s2, sid))) return;
      const ready = () => !!(s2._a && s2._a.data && s2._a.data[0] && s2._a.data[0].d && s2._a.data[0].d.sid === sid && (!s2._a.data[0].f || s2._a.data[0].f.k === f2.k));
      for (let t = 0; t < 60 && !ready(); t++) await new Promise(r => setTimeout(r, 50));
      if (!ready()) { if (typeof toast === "function") toast(I18N.t("dda.slow")); return; }      // the scan did not arrive: say so, no search on the previous peaks      // wait for that scan's peaks, not the previous ones
      return LIB.searchFrom(s2);
    }      // unit resolution: its own search (Da tolerances)
    if (!LIB.isHr(c.p)) return;
    const j = await J(`api/scan?k=${f2.k}&sid=${q.D.sid[q.j]}` + (window.HR ? HR.q() : "")), prec = q.D.tgt[q.j] ?? q.D.prec[q.j], rt = q.D.rt[q.j];
    const peaks = j.mz.map((/** @type {number} */ m, /** @type {number} */ i) => [m, j.y[i]]).filter((/** @type {number[]} */ v) => v[1] > 0);
    LIB.whatIs({ k: f2.k }, { peaks, prec, pol: f2.polarity === "positive" ? 1 : f2.polarity === "negative" ? -1 : 0, f: f2, rt, title: I18N.t("ctx.libMs1.title", { file: f2.label || "", rt: rt.toFixed(2), scan: q.D.sid[q.j] }) });
  } });
})();
