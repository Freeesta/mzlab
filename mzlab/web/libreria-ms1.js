// @ts-strict
// @ts-noany
"use strict";
// Full Scan (MS1) spectrum menu: «Search libraries…» on a peak that has an MS2 scan, straight into the result window of libreria-finestra.js (LIB.whatIs).
// A separate file only to keep libreria.js under its size limit; loaded after it (carica.js).
(() => {
// MS1 spectrum: right click on a peak that was fragmented (a flag of the Full Scan) -> the library search of its MS2, one step. Several MS2 of the ion: the one closest in time
// to the spectrum (the nearest precursor within the scan that triggered them); the tooltip says which. An MS2 of the same ion is looked up in the DDA scan list of the file.
/** @param {Bag} c */
const ms1Pick = c => {
  try {
    if (c.p.level !== 1 || !c.has || !window.DDA || !c.p._a) return null;
    const f = E.files[c.p.k]; if (!f || f.kind !== "full") return null;
    const D = DDA.ready(f.k); if (!D) { DDA.preload(f.k); return null; }
    const hit = DDA.ms2For(c.p, c.m); if (hit.length) return { D, j: hit[0].j, n: hit.length };
    if (c.p.r0 == null) return null;
    const h2 = DDA.ms2For(c.p, c.m, { rt: [c.p.r0, c.p.r1] }); return h2.length ? { D, j: h2[0].j, n: h2.length } : null;
  } catch (e) { return null; }
};
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "spec.libMs1", group: "ms2", order: 5, views: ["spec"], visible: (/** @type {Bag} */ c) => !!ms1Pick(c), needs: () => "lib",
  name: () => I18N.t("ctx.libSearch"), aria: (/** @type {Bag} */ c) => I18N.t("ctx.libMs1.aria", { mz: c.lab }),
  tip: (/** @type {Bag} */ c) => { const q = ms1Pick(c); return q ? I18N.t(q.n > 1 ? "ctx.libMs1.tipN" : "ctx.libMs1.tip", { rt: q.D.rt[q.j].toFixed(2), n: q.n }) : ""; },
  run: async (/** @type {Bag} */ c) => {
    const q = ms1Pick(c), f = E.files[c.p.k], f2 = f && window.DDA && DDA.ms2Item(f); if (!q || !f2) return;
    const j = await J(`api/scan?k=${f2.k}&sid=${q.D.sid[q.j]}` + (window.HR ? HR.q() : "")), prec = q.D.tgt[q.j] ?? q.D.prec[q.j], rt = q.D.rt[q.j];
    const peaks = j.mz.map((/** @type {number} */ m, /** @type {number} */ i) => [m, j.y[i]]).filter((/** @type {number[]} */ v) => v[1] > 0);
    LIB.whatIs({ k: f2.k }, { peaks, prec, pol: f2.polarity === "positive" ? 1 : f2.polarity === "negative" ? -1 : 0, f: f2, rt, title: `${f2.label || ""} · RT ${rt.toFixed(2)} min` });
  } });
})();
