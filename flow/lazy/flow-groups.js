// @ts-check
// Flow (administrator mode): the rows of one RT gathered under a group in the feature table view, from the edges of features.companions (`companions/1`, unit mass).
// A group is the rows linked by `companion_of` (each row names its parent; the chain ends at a row without one); nothing is removed or summed: the view only
// orders the rows, shows one row per group when asked, and names the members. The map draws the members of a group with one shape (mappa-feat.js).
(() => {
  "use strict";
  const G = /** @type {any} */ (globalThis), F = G.FLOW;
  const T = (/** @type {string} */ k, /** @type {any} */ p) => (G.I18N ? G.I18N.t(k, p) : k);

  /** row id -> the id that ends its chain of `companion_of`, for the rows linked to at least one other (a loop stops where it started) @param {any} doc companions/1 @returns {Map<number, number> | null} */
  F.rtGroups = doc => {
    if (!doc || !Array.isArray(doc.id) || !Array.isArray(doc.companion_of)) return null;
    /** @type {Map<number, number | null>} */ const up = new Map(doc.id.map((/** @type {number} */ id, /** @type {number} */ i) => [id, doc.companion_of[i] ?? null]));
    /** @type {Map<number, number>} */ const root = new Map(), size = new Map();
    for (const id of up.keys()) {
      let r = id; const seen = new Set([r]);
      for (let n = up.get(r); n != null && up.has(n) && !seen.has(n); n = up.get(r)) { r = n; seen.add(r); }
      root.set(id, r); size.set(r, (size.get(r) || 0) + 1);
    }
    for (const [id, r] of root) if ((size.get(r) || 0) < 2) root.delete(id);
    return root;
  };

  /** the column «Group» and the tab «Group» for PIPET.mount: the group number, its member count and the class they share (or «mixed») on the tallest ion; «↳ G3» on the others */
  F.groupHooks = () => ({
    extraCols: [{ key: "group", label: T("flow.grp.col"), sort: (/** @type {any} */ r) => (r.grp == null ? 1e9 : r.grp * 2 + (r.ghead ? 0 : 1)), cell: (/** @type {any} */ r) => cellText(r), text: (/** @type {any} */ r) => cellText(r) }],
    extraTabs: [{ key: "group", label: T("flow.grp.col"), fill: (/** @type {HTMLElement} */ panel, /** @type {any} */ r) => {
      const { el } = F;
      if (r.grp == null) { panel.append(el("p", { class: "fl-note", text: T("flow.grp.none") })); return; }
      const m = /** @type {any[]} */ (r.gmembers || []);
      panel.append(el("p", { text: T("flow.grp.n", { g: r.grp, n: m.length }) }),
        el("div", { class: "flx-tablewrap", tabindex: 0, role: "region", "aria-label": T("flow.grp.col") }, el("table", { class: "flx-table" },
          el("thead", {}, el("tr", {}, ...["ID", "m/z", "RT (min)", T("flow.grp.max")].map(h => el("th", { scope: "col", text: h })))),
          el("tbody", {}, ...m.map((/** @type {any} */ x) => el("tr", {}, el("td", { text: String(x.id) + (x.ghead ? " ★" : "") }), el("td", { text: Number(x.mz).toFixed(4) }), el("td", { text: Number(x.rt).toFixed(2) }), el("td", { text: Math.max(0, ...x.areas).toPrecision(3) })))))));
    } }],
  });
  const cellText = (/** @type {any} */ r) => (r.grp == null ? "" : r.ghead ? T("flow.grp.head", { g: r.grp, n: r.gsize, cls: r.gcls ?? T("flow.grp.mixed") }).trim() : "↳ G" + r.grp);
})();
