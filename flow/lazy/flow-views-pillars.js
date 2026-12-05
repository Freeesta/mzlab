// @ts-check
// Flow (administrator mode): the view of a pillars/1 (tp.pillars): how many rows have 0, 1, 2 or 3 pillars that support the link to the parent, then one line per product with the
// three pillars side by side (MS2, RT shift, kinetics), each a word and a mark with the numbers the step wrote. Nothing is combined or computed here: the counts and numbers are read
// from the text. The run report view hands a pillars/1 here (flow-report.js). Texts: flow.card.pil.* keys (lang/en/flow-card.js).
(() => {
  "use strict";
  const F = /** @type {any} */ (globalThis).FLOW;
  const T = (/** @type {string} */ k, /** @type {any} */ p) => { const I = /** @type {any} */ (globalThis).I18N; return I ? I.t(k, p) : k; };
  const fx = (/** @type {any} */ n, /** @type {number} */ d) => (n === null || n === undefined || !Number.isFinite(Number(n)) ? "–" : String(Math.round(Number(n) * 10 ** d) / 10 ** d));
  const MARK = /** @type {Record<string, string>} */ ({ supports: "✓", against: "✗", no_data: "–" });
  // the words of the signs, sides and reasons the step writes (keys written out so the catalog check sees them)
  const SIGN = /** @type {Record<string, string>} */ ({ supports: "flow.card.pil.sign.supports", against: "flow.card.pil.sign.against", no_data: "flow.card.pil.sign.noData" });
  const DIR = /** @type {Record<string, string>} */ ({ more_polar: "flow.card.pil.dir.morePolar", less_polar: "flow.card.pil.dir.lessPolar", free: "flow.card.pil.dir.free", null: "flow.card.pil.dir.null" });
  const WHY = /** @type {Record<string, string>} */ ({ no_ms2: "flow.card.pil.why.noMs2", not_compared: "flow.card.pil.why.notCompared", no_rule: "flow.card.pil.why.noRule", rule_free: "flow.card.pil.why.ruleFree",
    within_margin: "flow.card.pil.why.withinMargin", parent_not_decaying: "flow.card.pil.why.parentNotDecaying", no_time_course: "flow.card.pil.why.noTimeCourse" });
  const word = (/** @type {Record<string, string>} */ m, /** @type {any} */ v) => (m[String(v)] ? T(m[String(v)]) : String(v));

  /** one pillar as a short line: mark, sign word, then its numbers or its reason @param {string} kind @param {any} p */
  const cell = (kind, p) => {
    const head = `${MARK[p.sign] || "?"} ${word(SIGN, p.sign)}`;
    if (p.sign === "no_data") return `${head} (${word(WHY, p.reason)})`;
    if (kind === "ms2") return `${head}: ${T("flow.card.pil.ms2", { cos: fx(p.cos_mod, 2), equal: p.equal, shifted: p.shifted, losses: p.losses })}`;
    if (kind === "rt") return `${head}: ${T("flow.card.pil.rt", { shift: fx(p.shift_min, 2), seen: word(DIR, p.observed), want: word(DIR, p.expected) })}`;
    return `${head}: ${T("flow.card.pil.kin", { cls: p.class, parent: p.parent_class, tmax: fx(p.t_max_min, 1), half: fx(p.parent_t_half_min, 1) })}`;
  };

  /** pillars/1 → the summary line and the table @param {HTMLElement} host @param {any} doc @param {string} label */
  const open = (host, doc, label) => {
    const { el } = F, c = doc.counts || {}, h = c.by_supports || [0, 0, 0, 0];
    host.append(el("p", { class: "fl-note", "data-pillars": "counts", text: T("flow.card.pil.counts", { n0: h[0], n1: h[1], n2: h[2], n3: h[3] }) }));
    const rows = doc.rows || [];
    if (!rows.length) { host.append(el("p", { class: "fl-note", text: T("flow.card.pil.none", { label }) })); return; }
    F.drawTable(host, {
      caption: label, label: T("flow.card.pil.table", { label }),
      head: [T("flow.card.pil.col.row"), "m/z", "RT", T("flow.card.pil.col.change"), "MS2", T("flow.card.pil.col.rt"), T("flow.card.pil.col.kin"), T("flow.card.pil.col.n")],
      rows: rows.map((/** @type {any} */ r) => [String(r.id), fx(r.mz, 4), fx(r.rt_min, 2), r.delta || "", cell("ms2", r.ms2), cell("rt", r.rt), cell("kin", r.kinetics), String(r.n_supports)]),
      ids: rows.map((/** @type {any} */ r) => r.id),
    });
  };

  F.openPillars = open;
})();
