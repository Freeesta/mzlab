// @ts-check
// Flow (administrator mode): the class columns of the feature table view (`kinetic-cols/1`, written by table.kinetic_class with `columns` on). Read only: the arrays come from PIPEV.readFeat.
(() => {
  "use strict";
  const F = /** @type {any} */ (globalThis).FLOW;

  /** the columns of the class (`kinetic-cols/1`, written by table.kinetic_class with columns on): per condition the class, Max/T0, Max/blank, treated/dark, tmax and t1/2; none for a table without them. A number that is not there (NaN) shows empty, never 0 @param {any} data the table read by PIPEV.readFeat */
  F.kineticCols = data => {
    const conds = data.meta && data.meta.kinetic && data.meta.kinetic.conditions, classes = data.meta && data.meta.kinetic && data.meta.kinetic.classes;
    if (!Array.isArray(conds) || !data.kin_class || !data.id) return [];
    const at = new Map(/** @type {number[]} */ (Array.from(data.id)).map((id, i) => [id, i])), nc = conds.length;
    const val = (/** @type {any} */ a, /** @type {any} */ r, /** @type {number} */ c) => { const i = at.get(r.id); return i == null ? NaN : a[i * nc + c]; };
    const num = (/** @type {number} */ x) => (Number.isFinite(x) ? String(+x.toPrecision(4)) : "");
    /** @type {any[]} */ const cols = [];
    conds.forEach((/** @type {string} */ name, /** @type {number} */ c) => {
      const tag = nc > 1 ? ` (${name})` : "", cls = (/** @type {any} */ r) => { const i = at.get(r.id); return i == null ? "" : String(classes[data.kin_class[i * nc + c]] || ""); };
      cols.push({ key: "kin" + c + "_class", label: "Class" + tag, sort: cls, cell: cls, text: cls });
      [["max_t0", "Max/T0", "kin_max_t0"], ["max_blank", "Max/blank", "kin_max_blank"], ["treated_dark", "Treated/dark", "kin_treated_dark"], ["t_max", "tmax (min)", "kin_t_max"], ["t_half", "t½ (min)", "kin_t_half"]].forEach(([k, label, arr]) => {
        const v = (/** @type {any} */ r) => val(data[arr], r, c);
        cols.push({ key: "kin" + c + "_" + k, label: label + tag, num: true, sort: (/** @type {any} */ r) => (Number.isFinite(v(r)) ? v(r) : -1), cell: (/** @type {any} */ r) => num(v(r)), text: (/** @type {any} */ r) => num(v(r)) });
      });
    });
    return cols;
  };
})();
