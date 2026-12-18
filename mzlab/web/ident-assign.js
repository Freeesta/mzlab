// @ts-strict
// «Assign» of the Libraries tab (LIB-ASSIGN, part 2: the record stays in the session): the chosen candidate becomes the analyst's decision, distinct from
// «I am looking at it». The level is the one the rules propose for the best candidate (livelli.js, high resolution only: low resolution stays without level,
// Principle 1) and the user can change it; the program never assigns by itself. A card under the mirror shows the 2D structure, the InChIKey and the SMILES with a copy
// button. The decision is logged (WORKFLOW.logOp). Saving into a campaign's feature table comes with the tab opened from a feature row (issue 5854).
import { smilesSvg } from "./mol-svg.js";

/** @typedef {{ key: string, name: string, ik: string, formula: string, smiles: string, adduct: string, lib: string, accession: string, ent: number, cos: number, shared: number, level: string, proposed: string, on: string }} Assignment */
/** One assignment per spectrum (the key of the search), kept for the session. */
const DONE = /** @type {Map<string, Assignment>} */ (new Map());
const LV = () => /** @type {any} */ (window).LIVELLI;
const idOf = (/** @type {any} */ r) => `${r.lib}\u0001${r.accession}`;
/** Whether the candidate `r` is the assigned one of the search `key`. */
export const isAssigned = (/** @type {string} */ key, /** @type {any} */ r) => { const a = DONE.get(key); return !!(a && r && a.lib === r.lib && a.accession === r.accession); };

/** The level the rules propose for this search and whether it belongs to the chosen candidate (it belongs to the best one). `null` without a high-resolution spectrum. */
function proposal(/** @type {any} */ res, /** @type {any} */ r) {
  if (!res.hr || !LV()) return null;
  const cands = res.results.map((/** @type {any} */ x) => ({ name: x.name, ik: x.ik, ent: x.ent, cos: x.cos, shared: x.shared, dprec: x.dprec, nlib: 1, lib: x.lib }));
  const a = LV().assess({ cands, nScans: 1, std: null, formulaUnique: false });
  const mine = !!(a.best && LV().same(a.best, { name: r.name, ik: r.ik }));
  return { proposed: mine ? String(a.proposed) : "", mine, res: a };
}
/** The levels the user may choose: those the rules accept for this proposal (the chemist's 2b only from 2a, 3a, 3b or 4; 1 only with a standard, which the tab does not mark). */
const choices = (/** @type {string} */ proposed) => (LV().ORDER || []).filter((/** @type {string} */ l) => LV().decide({ proposed, decided: null, std: null }, l).ok);

/** The block under the mirror: level, «Assign» and the card of the chosen candidate. */
export function assignHtml(/** @type {any} */ res, /** @type {number} */ pick) {
  const r = res.results[pick]; if (!r) return "";
  const p = proposal(res, r), a = DONE.get(res.key), mine = isAssigned(res.key, r), tag = (/** @type {string} */ l) => (l ? `${LV().tag(l)} ${LV().name(l)}` : I18N.t("bn.idn.asg.none"));
  const opts = p ? ["", ...choices(p.proposed)].map(l => h`<option value="${l}" ${raw(l === (mine && a ? a.level : p.proposed) ? "selected" : "")}>${tag(l)}</option>`).join("") : "";
  const sel = p ? h`<label class="sm">${I18N.t("bn.idn.asg.level")} <select id="idn-lvl" title="${I18N.t("bn.idn.asg.levelTip")}">${raw(opts)}</select></label>` : "";
  const state = mine && a ? h`<span class="chip" id="idn-asg-ok" role="status">✓ ${a.level ? I18N.t("bn.idn.asg.done", { name: a.name, lvl: LV().tag(a.level) }) : I18N.t("bn.idn.asg.doneNo", { name: a.name })}</span><button type="button" id="idn-asg-clear" title="${I18N.t("bn.idn.asg.clearTip")}">${I18N.t("bn.idn.asg.clear")}</button>` : "";
  const note = p && !p.mine ? h`<div class="sm muted">${I18N.t("bn.idn.asg.notBest")}</div>` : "";
  const id = (/** @type {string} */ k, /** @type {string} */ lab, /** @type {string} */ v) => v ? h`<div class="sm"><span class="muted">${lab}</span> <span class="sel-text" data-copy="${k}">${v}</span> <button type="button" data-asg-cp="${k}" title="${I18N.t("bn.idn.asg.copyTip", { what: lab })}">${I18N.t("bn.idn.asg.copy")}</button></div>` : "";
  return h`<div id="idn-asg" class="idn-asg"><div class="idn-row"><button type="button" id="idn-assign" title="${I18N.t("bn.idn.asg.goTip")}">${I18N.t("bn.idn.asg.go")}</button>${raw(sel)}${raw(state)}</div>${raw(note)}
    <div class="idn-card"><div id="idn-mol" class="idn-mol" aria-label="${I18N.t("bn.idn.asg.mol")}"></div><div>${raw(id("ik", I18N.t("bn.idn.asg.ik"), String(r.ik || "")))}${raw(id("smiles", I18N.t("bn.idn.asg.smiles"), String(r.smiles || "")))}</div></div></div>`;
}

/** Draws the structure and wires «Assign», «Clear» and the copy buttons. `redraw` draws the tab again; `res`/`pick` are the table shown. */
export function wireAssign(/** @type {HTMLElement} */ b, /** @type {any} */ res, /** @type {number} */ pick, /** @type {() => void} */ redraw) {
  const r = res && res.results[pick], root = b.querySelector("#idn-asg"); if (!r || !root) return;
  const mol = /** @type {HTMLElement | null} */ (root.querySelector("#idn-mol")), smi = String(r.smiles || "");
  if (mol) { if (!smi) mol.textContent = I18N.t("bn.idn.asg.noStruct"); else smilesSvg(smi, 220, 150, "idn").then((/** @type {string | null} */ svg) => { if (mol.isConnected) { if (svg) mol.innerHTML = svg; else mol.textContent = I18N.t("bn.idn.asg.noStruct"); } }); }
  const log = (/** @type {string} */ op, /** @type {any} */ d) => { const w = /** @type {any} */ (window); if (w.WORKFLOW && w.WORKFLOW.logOp) w.WORKFLOW.logOp(op, d); };
  const go = /** @type {HTMLElement | null} */ (root.querySelector("#idn-assign"));
  if (go) go.onclick = () => {
    const sel = /** @type {HTMLSelectElement | null} */ (root.querySelector("#idn-lvl")), p = proposal(res, r);
    /** @type {Assignment} */ const a = { key: res.key, name: String(r.name || ""), ik: String(r.ik || ""), formula: String(r.formula || ""), smiles: smi, adduct: String(r.type || ""), lib: String(r.lib || ""), accession: String(r.accession || ""),
      ent: r.ent, cos: r.cos, shared: r.shared, level: sel ? sel.value : "", proposed: p ? p.proposed : "", on: new Date().toISOString() };
    DONE.set(res.key, a); log("library_assign", { ...a, key: undefined }); redraw();
  };
  const clr = /** @type {HTMLElement | null} */ (root.querySelector("#idn-asg-clear"));
  if (clr) clr.onclick = () => { const a = DONE.get(res.key); DONE.delete(res.key); if (a) log("library_assign_clear", { name: a.name, ik: a.ik, lib: a.lib, accession: a.accession }); redraw(); };
  root.querySelectorAll("button[data-asg-cp]").forEach(c => { const e = /** @type {HTMLElement} */ (c); e.onclick = () => {
    const v = String(root.querySelector(`[data-copy="${e.dataset.asgCp}"]`)?.textContent || ""), done = () => { e.textContent = I18N.t("bn.idn.asg.copied"); };
    if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(v).then(done, () => {}); else done();
  }; });
}
