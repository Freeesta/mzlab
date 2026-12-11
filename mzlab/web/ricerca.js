// @ts-check
// @ts-strict
"use strict";
// Search box, results part (the palette is paletta.js): reads what was typed and says what it is compatible with, never a verdict.
// A number -> neutral loss, adduct shift or contaminant (Rust, mz-match/1); a formula -> its mass and m/z of the common adducts (Rust, formula);
// «m/z 305.1», «rt 4.2», «4.2 min» -> jump (XIC of that m/z, cursor of the chromatogram to that RT); a number also offers them; a formula also offers the XIC of its
// common adducts; with a feature table open (TABELLA) a number, a jump, a formula, a name of the lists or «feature 12» also lists the features of the table
// that fit (click: the time profile of the row); a word that is one name of the contaminant lists offers its XIC (the commands of the palette answer the other words). The tables are the ones of the panels (LOSSES, QADD, QADD_VIEW, api/contaminants): nothing is copied here.

/** @typedef {{ic: string, chip: string, html: string, detail: string, run: () => void, expand?: RicRow[]}} RicRow */
/** @typedef {{id: string, title: string, rows: RicRow[]}} RicGroup */

const ricT = (/** @type {string} */ k, /** @type {any} */ p = {}) => I18N.t(k, p);
const RIC_IC = (/** @type {string} */ d) => `<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">${d}</svg>`;
const RIC_ICON = {
  loss: RIC_IC('<path d="M3 5h10M3 8h6M3 11h3"/>'),
  adduct: RIC_IC('<path d="M8 3v10M3 8h10"/>'),
  cont: RIC_IC('<path d="M6 2.5h4M7 2.5v4L3.5 12.5a1 1 0 0 0 .9 1.5h7.2a1 1 0 0 0 .9-1.5L9 6.5v-4"/>'),
  xic: RIC_IC('<path d="M2 13h12"/><path d="M3 12c2-7 3-7 5 0s3 3 5-3"/>'),
  rt: RIC_IC('<path d="M8 2v12M3 6l-1 2 1 2M13 6l1 2-1 2"/>'),
  pattern: RIC_IC('<path d="M3 13V4M6.5 13V8M10 13V10.5M13.5 13v-1.5"/>'),
  feature: RIC_IC('<path d="M2.5 3h11v10h-11zM2.5 6.5h11M6.5 3v10"/>'),
  formula: RIC_IC('<circle cx="8" cy="8" r="2"/><path d="M8 2v3M8 11v3M2.5 5l2.6 1.5M10.9 9.5l2.6 1.5M2.5 11l2.6-1.5M10.9 6.5l2.6-1.5"/>')
};
const RIC_MAX_ADDUCTS = 4;

const RIC_NUMBER = /^[+\-−]?\s*\d+(?:[.,]\d+)?$/;
// strict formula (element symbols with their digits, groups in brackets) with an optional adduct: C6H12O6, C6H12O6+Na, C9H8O4 [M-H]-
const RIC_FORMULA = /^(?:[A-Z][a-z]?\d*|\([A-Za-z0-9()]*\)\d*)+(?:\s*\[?M?[+-][A-Za-z0-9]+\]?[+-]?)?$/;

// «m/z 305.1», «mz 305,1» -> {mz}; «rt 4.2», «t 4.2», «4.2 min» -> {rt}; null for anything else
const RIC_MZ = /^m\/?z\s*[:=]?\s*(\d+(?:[.,]\d+)?)$/i, RIC_RT = /^(?:r?t\s*[:=]?\s*(\d+(?:[.,]\d+)?)(?:\s*min)?|(\d+(?:[.,]\d+)?)\s*min)$/i;
/** @param {string} q  @returns {{mz?: number, rt?: number} | null} */
function ricJumpOf(q) {
  const s = q.trim(), a = RIC_MZ.exec(s), b = RIC_RT.exec(s), num = (/** @type {string} */ t) => Number(t.replace(",", "."));
  return a ? { mz: num(a[1]) } : b ? { rt: num(b[1] || b[2]) } : null;
}

// «frag 91.0542», «nl 43.99», «product 91.05 65.04»: the MS2 scans that hold a fragment or lose a neutral mass (ricerca-frammento.js, lazy)
const RIC_FRAG = /^\s*(?:frag(?:ment)?s?|product|nl|loss(?:es)?)\s+\S/i;
/** @param {string} q  @returns {"number" | "formula" | "jump" | "word" | "empty"} */
function ricClassify(q) {
  const s = q.trim();
  if (!s) return "empty";
  if (ricJumpOf(s)) return "jump";
  if (RIC_NUMBER.test(s)) return "number";
  if (RIC_FORMULA.test(s) || (/\d/.test(s) && /^[a-z0-9()+\-\s[\]]+$/i.test(s) && /^[a-z]/i.test(s))) return "formula";
  return "word";
}

const ricHrNow = () => (typeof window.TBL_HR === "function" ? !!window.TBL_HR() : true);
// ion names with the subscript counts and the charge as a superscript, the one formatter of the page (fmtAdduct, explore.js)
const ricAd = (/** @type {string} */ a) => (typeof window.fmtAdduct === "function" ? window.fmtAdduct(a) : EH(a));
const ricF = (/** @type {string} */ f) => (typeof window.fmtFormula === "function" ? window.fmtFormula(f) : EH(f));
/** A message whose values are already html (formulas, ions): the text around them is escaped, the values are put in after. */
function ricTH(/** @type {string} */ k, /** @type {Record<string, string>} */ vals) {
  const keys = Object.keys(vals), ph = Object.fromEntries(keys.map((x, i) => [x, `\u0001${i}\u0002`]));
  return EH(ricT(k, ph)).replace(/\u0001(\d+)\u0002/g, (_, i) => vals[keys[+i]]);
}
const ricSg = (/** @type {number} */ x) => (x >= 0 ? "+" : "−") + Math.abs(x).toFixed(4);

// ------------------------------------------------------------------ the contaminant list (api/contaminants), read once
/** @type {Promise<any[]> | null} */
let ricContP = null;
function ricContaminants() {
  if (!ricContP) {
    ricContP = fetch("api/contaminants").then(r => r.json())
      .then(j => (j.lists || []).flatMap((/** @type {any} */ l) => l.items || []).filter((/** @type {any} */ i) => Number.isFinite(i.mz)))
      .catch(() => []);
  }
  return ricContP;
}

// ------------------------------------------------------------------ jumps and XIC (the actions of the panels: openXic, the cursor of the chromatogram)
const ricHasScans = () => typeof window.hasScanData === "function" && !!window.hasScanData();
const ricChrom = () => { const a = typeof E !== "undefined" ? E.active : null; return a && a.type === "chrom" && E.panels.includes(a) ? a : typeof E !== "undefined" ? E.panels.find((/** @type {any} */ q) => q.type === "chrom" && q._a && q._a.sr && q._a.sr.length) || null : null; };
/** The cursor of the chromatogram to this RT (minutes), clamped to the data; the linked spectra follow. */
function ricGoRt(/** @type {number} */ rt, /** @type {any} */ panel = null) {
  const p = panel || ricChrom(); if (!p || !p._a) return;
  const f = p._a.full, t = Math.min(Math.max(rt, f[0]), f[1]), s = typeof scanStep === "function" ? scanStep() : 0.01;
  p.cur = t;
  setActive(p);
  if (p.zoom && (t < p.zoom[0] || t > p.zoom[1])) { const w = p.zoom[1] - p.zoom[0]; zoomTo(p, t - w / 2, t + w / 2); } else draw(p);      // zoomTo redraws
  pushLinked(p, t - s / 2, t + s / 2, p._sk != null ? p._sk : E.cur, true, {});
}
const ricGoMz = (/** @type {number} */ mz) => openXic(null, { mz, diretto: true });
/** «In the open files» of an m/z (ricerca-dove.js, loaded on demand): no group without scan files or when the engine does not answer. */
async function ricWhere(/** @type {number} */ mz) {
  if (!ricHasScans() || !(mz > 0)) return [];
  try { await loadScript("ricerca-dove.js"); return /** @type {RicGroup[]} */ (await RICDOVE.groups(mz)); } catch (_) { return []; }
}
/** @param {{mz?: number, rt?: number}} j  @returns {RicRow[]} */
function ricJumpRows(j) {
  /** @type {RicRow[]} */
  const rows = [];
  if (j.mz != null && ricHasScans()) rows.push({ ic: RIC_ICON.xic, chip: ricT("pal.k.xic"), html: EH(ricT("pal.go.mz", { mz: String(j.mz) })), detail: "", run: () => ricGoMz(/** @type {number} */ (j.mz)) });
  if (j.rt != null && ricChrom()) rows.push({ ic: RIC_ICON.rt, chip: ricT("pal.k.go"), html: EH(ricT("pal.go.rt", { rt: String(j.rt) })), detail: "", run: () => ricGoRt(/** @type {number} */ (j.rt)) });
  return rows;
}
/** XIC of a formula: the adducts of the polarity of the files (or the typed adduct) in one panel. */
function ricXicRows(/** @type {string} */ formula, /** @type {string[]} */ adducts) {
  if (!ricHasScans() || !formula || !adducts.length) return [];
  return [{ ic: RIC_ICON.xic, chip: ricT("pal.k.xic"), html: ricTH("pal.go.xic", { f: ricF(formula), ad: adducts.map(ricAd).join(", ") }), detail: "", run: () => openXic(null, { formula, adduct: adducts[0], adducts, diretto: true }) }];
}
/** The jump rows of what was typed (a jump, a number) and the XIC of a name of the lists. */
async function ricForJump(/** @type {string} */ q) {
  const j = ricJumpOf(q), rows = j ? ricJumpRows(j) : [];
  return [...(rows.length ? [{ id: "jump", title: ricT("pal.res.jump"), rows }] : []), ...(j && j.mz != null ? await ricWhere(j.mz) : []), ...(j ? ricForTable(j) : [])];
}
async function ricForWord(/** @type {string} */ q) {
  const hasTable = typeof TABELLA !== "undefined" && !!TABELLA.table;
  if (q.trim().length < 3 || (!ricHasScans() && !hasTable)) return [];
  try { await Promise.all([loadScript("ask-suggerisci.js"), loadScript("liste-nomi.js")]); await LISTE.ready(); } catch (_) { return []; }
  const names = /** @type {any[]} */ (LISTENOMI.suggest(q, 3));
  const rows = ricHasScans() ? names.flatMap(r => ricXicRows(r.formula, [r.adduct || "[M+H]+"]).map(x => ({ ...x, html: `${EH(r.name)} <span class="pal-d">${ricF(r.formula)}</span>` }))) : [];
  /** @type {RicGroup[]} */
  const groups = rows.length ? [{ id: "xicname", title: ricT("pal.res.xic"), rows }] : [];
  // the compound of the lists is looked for in the table at the m/z of its ion
  if (hasTable) for (const r of names) { const mz = await ricIonMz(r.formula, r.adduct || "[M+H]+"); if (mz != null) groups.push(...ricForTable({ mz }, r.name)); }
  return groups;
}

// ------------------------------------------------------------------ the feature table of the page (TABELLA, «Statistica» panel): features and compounds
const RIC_FEAT_ID = /^(?:#|id\s*[:=]?\s*|feature\s*#?\s*|row\s*#?\s*)(\d+)$/i, RIC_MAX_FEAT = 5;
/** The features of the table that fit {id}, {mz} (within 5 ppm in HR, ±0.5 in LR, or any of {mzs}) or {rt} (±0.1 min), nearest first. Pure.
 * @param {any[]} feats  @param {{id?: string, mz?: number, mzs?: number[], rt?: number}} q  @param {boolean} hr  @returns {any[]} */
function ricTableHits(feats, q, hr) {
  const dist = (/** @type {any} */ f) => {
    if (q.id != null) return String(f.id) === q.id ? 0 : -1;
    const targets = q.mzs || (q.mz != null ? [q.mz] : []);
    if (targets.length) { const d = targets.reduce((a, m) => Math.min(a, Math.abs(f.mz - m)), Infinity); return d <= (hr ? f.mz * 5e-6 : 0.5) ? d : -1; }
    if (q.rt != null) { const d = Math.abs(f.rt - q.rt); return d <= 0.1 ? d : -1; }
    return -1;
  };
  return feats.map(f => ({ f, d: dist(f) })).filter(x => x.d >= 0).sort((a, b) => a.d - b.d).slice(0, RIC_MAX_FEAT).map(x => x.f);
}
/** @param {{id?: string, mz?: number, mzs?: number[], rt?: number}} q  @param {string} [label] a compound name to show first  @returns {RicGroup[]} */
function ricForTable(q, label) {
  const tb = typeof TABELLA !== "undefined" ? TABELLA.table : null;
  if (!tb || !tb.features.length || typeof PROFILO === "undefined") return [];
  const hr = ricHrNow();
  const rows = ricTableHits(tb.features, q, hr).map((/** @type {any} */ f) => ({
    ic: RIC_ICON.feature, chip: ricT("pal.k.feat"),
    html: `${label ? EH(label) + " · " : ""}${EH(ricT("pal.row.feat", { id: String(f.id) }))} <span class="pal-d">${EH(ricT("pal.row.featd", { mz: Number(f.mz).toFixed(hr ? 4 : 1), rt: Number(f.rt).toFixed(2) }))}</span>`,
    detail: "", run: () => { PROFILO.show(f.mz, f.rt); }
  }));
  return rows.length ? [{ id: "table", title: ricT("pal.res.table"), rows }] : [];
}
/** m/z of a formula with an adduct (the engine's), null when it is not a formula. */
async function ricIonMz(/** @type {string} */ formula, /** @type {string} */ adduct) {
  try { const j = await (await fetch(`api/formula?f=${encodeURIComponent(formula)}&adduct=${encodeURIComponent(adduct)}`)).json(); return j && !j.error && Number.isFinite(j.mz) ? Number(j.mz) : null; } catch (_) { return null; }
}

// ------------------------------------------------------------------ number
const RIC_GO = {
  loss: (/** @type {number} */ x) => { if (window.BARRA) BARRA.setTab("losses", { q: String(x) }); },
  adduct: (x = /** @type {number | null} */ (null)) => { if (window.BARRA) BARRA.setTab("adducts", x != null ? { q: String(x) } : {}); },
  cont: (/** @type {number} */ x) => { if (window.LISTE) LISTE.open({ mz: x, hr: ricHrNow() }); }
};

/** @param {number} x  @param {string} q  @returns {Promise<RicGroup[]>} */
async function ricForNumber(x, q) {
  const hr = typeof CALCQUI !== "undefined" ? CALCQUI.isHr(CALCQUI.arg(q, 0)) : ricHrNow();      // as the calculator: 18 unit, 18.011 HR
  const items = await ricContaminants();
  const body = {
    x, hr, tol_mda: 3, tol_ppm: 5,
    losses: (typeof LOSSES !== "undefined" ? LOSSES : []).map((/** @type {any} */ l) => ({ id: l.f, f: l.f })),
    adducts: (window.QADD || []).map((/** @type {any} */ a) => ({ id: a.n, k: a.k, add: a.add || "", sub: a.sub || "", z: a.z })),
    contam: items.map((i, n) => ({ id: String(n), mz: i.mz, pol: i.pol || 0 }))
  };
  const r = await (await fetch("api/ricerca", { method: "POST", body: JSON.stringify(body) })).json();
  if (!r || r.error || !Array.isArray(r.hits)) return [];
  const cat = await CALCADD.catalog();
  const lossName = (/** @type {string} */ f) => { const l = (typeof LOSSES !== "undefined" ? LOSSES : []).find((/** @type {any} */ z) => z.f === f); return l ? ricT(l.name) : ""; };
  const detail = (/** @type {any} */ h) => (hr ? ricT("pal.d.hr", { d: ricSg(h.error_mda / 1000), ppm: (h.error_ppm >= 0 ? "+" : "−") + Math.abs(h.error_ppm).toFixed(1) }) : ricT("pal.d.lr"));
  /** @type {RicRow[]} */
  const rows = r.hits.map((/** @type {any} */ h) => {
    const d = detail(h);
    if (h.kind === "loss") {
      const nm = lossName(h.id);
      return { ic: RIC_ICON.loss, chip: ricT("pal.k.loss"), html: ricF(h.id) + (nm ? ` <span class="pal-d">${EH(nm)}</span>` : ""), detail: d, run: () => RIC_GO.loss(x) };
    }
    if (h.kind === "adduct") {
      const v = cat.find(a => a.n === h.id);
      const sh = v ? ` <span class="pal-d">${CALCADD.shiftText(v)}</span>` : "";
      return { ic: RIC_ICON.adduct, chip: ricT("pal.k.adduct"), html: EH(h.id) + sh, detail: d, run: () => RIC_GO.adduct() };
    }
    const it = items[+h.id] || {};
    const nm = it.name || "";
    const mz = hr ? Number(it.mz).toFixed(4) : String(Math.round(it.mz));
    return { ic: RIC_ICON.cont, chip: ricT("pal.k.cont"), html: EH(nm) + ` <span class="pal-d">${ricAd(it.adduct || "")} m/z ${mz}</span>`, detail: d, run: () => RIC_GO.cont(x) };
  });
  if (r.more > 0) rows.push({ ic: RIC_ICON.cont, chip: ricT("pal.k.cont"), html: EH(ricT("pal.more", { n: r.more })), detail: "", run: () => RIC_GO.cont(x) });
  return rows.length ? [{ id: "compat", title: ricT("pal.res.compat"), rows }] : [];
}

// ------------------------------------------------------------------ isotope pattern and compound links
const RIC_EXT = RIC_IC('<path d="M9 2.5h4.5V7M13.5 2.5L7.5 8.5M11.5 9.5v3a1 1 0 0 1-1 1h-7a1 1 0 0 1-1-1v-7a1 1 0 0 1 1-1h3"/>');
/** The unit-resolution pattern of the ion (Rust, ion_pattern/1) as one row: a small bar chart, its numbers in the label for readers and the data table.
 * @param {string} f neutral formula  @param {string} ad adduct name  @param {() => void} run  @returns {Promise<RicRow[]>} */
async function ricPatternRows(f, ad, run) {
  const r = await fetch(`api/ion_pattern?f=${encodeURIComponent(f)}&adduct=${encodeURIComponent(ad)}`);
  const j = await r.json();
  const pk = j && !j.error && Array.isArray(j.peaks) ? j.peaks.filter((/** @type {any} */ p) => p.abundance_pct >= 0.5).slice(0, 8) : [];
  if (!pk.length) return [];
  const hr = ricHrNow();
  const list = pk.map((/** @type {any} */ p) => `${hr ? Number(p.mz).toFixed(4) : Math.round(p.mz)} (${p.abundance_pct.toFixed(p.abundance_pct < 10 ? 1 : 0)}%)`).join(", ");
  // a small stick spectrum, one slot per mass step: sticks as high as the abundance, the % above, M, M+1, M+2… and the m/z below
  const m0 = Number(pk[0].mz), SW = 66, slots = pk.reduce((/** @type {number} */ m, /** @type {any} */ p) => Math.max(m, Math.round(Number(p.mz) - m0) + 1), 3), H0 = 40, TOP = 14;
  const sticks = pk.map((/** @type {any} */ p) => {
    const k = Math.max(0, Math.round(Number(p.mz) - m0)), x = k * SW + SW / 2, a = p.abundance_pct, h = Math.max(2, Math.round(H0 * a / 100)), y = TOP + H0 - h;
    const mzt = hr ? Number(p.mz).toFixed(4) : String(Math.round(p.mz));
    return `<line x1="${x}" x2="${x}" y1="${TOP + H0}" y2="${y}" stroke="var(--accent)" stroke-width="3" stroke-linecap="round"/>` +
      `<text x="${x}" y="${y - 3}" text-anchor="middle" class="pal-sp-a">${a.toFixed(a < 10 ? 1 : 0)}%</text>` +
      `<text x="${x}" y="${TOP + H0 + 13}" text-anchor="middle" class="pal-sp-n">${k ? "M+" + k : "M"}</text><text x="${x}" y="${TOP + H0 + 25}" text-anchor="middle" class="pal-sp-m">${mzt}</text>`;
  }).join("");
  const svg = `<svg class="pal-sp" width="${slots * SW}" height="${TOP + H0 + 30}" viewBox="0 0 ${slots * SW} ${TOP + H0 + 30}" aria-hidden="true" focusable="false"><line x1="0" x2="${slots * SW}" y1="${TOP + H0}" y2="${TOP + H0}" stroke="var(--line)"/>${sticks}</svg>`;
  const mz = hr ? Number(pk[0].mz).toFixed(4) : String(Math.round(pk[0].mz));
  const html = `<span class="pal-iso" role="group" aria-label="${EH(ricT("pal.iso.label", { list }))}">${ricAd(ad)} <span class="pal-d">· m/z ${mz} · ${EH(ricT("pal.iso.peaks", { n: pk.length }))}</span>${svg}</span>`;
  return [{ ic: RIC_ICON.pattern, chip: ricT("pal.k.iso"), html, detail: "", run }];
}
/** The actions on the compound: the two web pages, opened only when chosen (nothing is sent before).
 * @param {string} f  @returns {RicRow[]} */
function ricLinkRows(f) {
  const link = (/** @type {string} */ k, /** @type {() => void} */ run) => ({ ic: RIC_EXT, chip: ricT("pal.k.link"), html: ricTH(k, { f: ricF(f) }), detail: "", run });
  return [
    link("pal.go.pubchem", () => { window.open(`https://pubchem.ncbi.nlm.nih.gov/#query=${encodeURIComponent(f)}`, "_blank", "noopener"); }),
    link("pal.go.bio", () => { if (window.openBT) window.openBT(); })
  ];
}

// ------------------------------------------------------------------ formula
// an adduct written after the formula (C6H12O6+Na, C9H8O4-H, C9H8O4 [M-H]-): the text is already an ion
const ricEmbedded = (/** @type {string} */ text) => /\[M[^\]]*\][+-]?$/.test(text) || /[A-Za-z0-9)][+-][A-Za-z0-9]+$/.test(text);
async function ricFormulaCall(/** @type {string} */ text, /** @type {string} */ ad) {
  const r = await fetch(`api/formula?f=${encodeURIComponent(text)}&adduct=${encodeURIComponent(ad)}`);
  const j = await r.json();
  return j && !j.error ? j : null;
}
/** The ion a typed formula stands for, read as the search box reads it (the engine, api/formula): null when no adduct is written after it.
 * @param {string} q  @returns {Promise<{formula: string, adduct: string} | null>} */
async function ricIon(q) {
  const text = q.trim().replace(/\s+/g, "");
  if (!ricEmbedded(text)) return null;
  const j = await ricFormulaCall(text, "none");
  return j && j.adduct ? { formula: j.formula, adduct: j.adduct } : null;
}
/** @param {string} q  @returns {Promise<RicGroup[]>} */
async function ricForFormula(q) {
  const hr = ricHrNow();
  const text = q.trim().replace(/\s+/g, "");
  const embedded = ricEmbedded(text), call = (/** @type {string} */ ad) => ricFormulaCall(text, ad);
  const go = (/** @type {string} */ f) => () => {
    RIC_GO.adduct();
    setTimeout(() => { const i = /** @type {HTMLInputElement | null} */ (document.querySelector("#calcin")); if (i) { i.value = f; i.dispatchEvent(new Event("input", { bubbles: true })); } }, 120);
  };
  /** @type {RicRow[]} */
  const rows = [];
  if (embedded) {
    const j = await call("none");
    if (j && j.adduct) {
      const mz = hr ? Number(j.mz).toFixed(4) : String(j.mz0);
      const d = ricT("pal.formula.ion", { adduct: j.adduct });
      rows.push({ ic: RIC_ICON.formula, chip: ricT("pal.k.ion"), html: `${ricF(j.formula)} <span class="pal-d">${ricAd(j.adduct || "")}</span> · m/z <b>${mz}</b>`, detail: d, run: go(j.formula) });
      rows.push(...ricXicRows(text, ["none"]).map(r => ({ ...r, html: ricTH("pal.go.ion", { f: ricF(j.formula), ad: ricAd(j.adduct || "") }) })));
      rows.push(...await ricPatternRows(j.formula, j.adduct || "", go(j.formula)), ...ricLinkRows(j.formula));
      return [{ id: "formula", title: ricT("pal.res.formula"), rows }, ...await ricWhere(Number(j.mz)), ...ricForTable({ mz: Number(j.mz) }, j.formula)];
    }
  }
  const j = await call("");
  if (!j) return [];
  const M = hr ? Number(j.neutral_da).toFixed(4) : String(j.neutral0);
  rows.push({ ic: RIC_ICON.formula, chip: ricT("pal.k.formula"), html: `${ricF(j.formula)} <span class="pal-d">${EH(ricT("pal.formula.mass", { m: M }))}</span>`, detail: "", run: go(j.formula) });
  const view = (await CALCADD.table(j.formula, "", "", "")).rows.map(a => ({ ...a, mz: hr ? String(a.mz4) : String(a.nominal) }));
  const pol = typeof E !== "undefined" && E.files.some((/** @type {any} */ f) => !f.gone && f.polarity === "negative") && !E.files.some((/** @type {any} */ f) => !f.gone && f.polarity === "positive") ? -1 : 1;
  // the ion of the active polarity first ([M+H]+ in ESI+); the other common ones stay behind one row, shown when it is chosen
  const ionRow = (/** @type {any} */ a) => ({ ic: RIC_ICON.adduct, chip: ricT("pal.k.ion"), html: `${ricAd(a.n)} · m/z <b>${a.mz}</b>`, detail: "", run: go(j.formula) });
  const common = view.filter((/** @type {any} */ a) => a.common && a.pol === pol).slice(0, RIC_MAX_ADDUCTS);
  if (common.length) rows.push(ionRow(common[0]));
  if (common.length > 1) rows.push({ ic: RIC_ICON.adduct, chip: "", html: `<span class="pal-d">${EH(ricT("pal.more.ions", { n: common.length - 1 }))}</span>`, detail: "", run: () => { /* replaced by the rows below */ }, expand: common.slice(1).map(ionRow) });
  const ok = typeof XIC_ADDUCTS !== "undefined" ? XIC_ADDUCTS : [];
  rows.push(...ricXicRows(j.formula, view.filter((/** @type {any} */ a) => a.common && a.pol === pol && ok.includes(a.n)).slice(0, RIC_MAX_ADDUCTS).map((/** @type {any} */ a) => a.n)));
  const first = view.find((/** @type {any} */ a) => a.common && a.pol === pol);
  if (first) rows.push(...await ricPatternRows(j.formula, first.n, go(j.formula)));
  rows.push(...ricLinkRows(j.formula));
  const ions = view.filter((/** @type {any} */ a) => a.common && a.pol === pol).map((/** @type {any} */ a) => Number(a.mz4)).filter(Number.isFinite);
  return [{ id: "formula", title: ricT("pal.res.formula"), rows }, ...ricForTable({ mzs: ions }, j.formula)];
}

/** What the text is compatible with, as groups of rows; the palette shows them above or below the commands. A failure is an empty answer.
 * @param {string} q  @returns {Promise<{kind: string, groups: RicGroup[]}>} */
async function ricRisultati(q) {
  const kind = ricClassify(q);
  try {
    const idm = RIC_FEAT_ID.exec(q.trim());
    if (RIC_FRAG.test(q) && ricHasScans()) { await loadScript("ricerca-frammento.js"); return { kind: "jump", groups: await RICFRAG.groups(q) }; }
    if (idm) return { kind: "word", groups: ricForTable({ id: idm[1] }) };      // «feature 12», «#12», «id 12»: before the guess of the kind
    if (kind === "number") {
      const x = Number(q.trim().replace(/\s+/g, "").replace(",", ".").replace("−", "-"));
      const ax = Math.abs(x), f = ricChrom() && ricChrom()._a ? ricChrom()._a.full : null;
      const jump = ricJumpRows({ mz: ax, rt: f && ax >= f[0] && ax <= f[1] ? ax : undefined });
      return { kind, groups: Number.isFinite(x) ? [...await ricForNumber(ax, q), ...(jump.length ? [{ id: "jump", title: ricT("pal.res.jump"), rows: jump }] : []), ...await ricWhere(ax), ...ricForTable({ mz: ax })] : [] };
    }
    if (kind === "jump") return { kind, groups: await ricForJump(q) };
    if (kind === "word") return { kind, groups: await ricForWord(q) };
    if (kind === "formula") return { kind, groups: await ricForFormula(q) };
  } catch (_) { /* no engine for this route (reference engine of the tests): no results, the commands remain */ }
  return { kind, groups: [] };
}

const RICERCA = { classify: ricClassify, risultati: ricRisultati, ion: ricIon, tableHits: ricTableHits };

if (typeof window !== "undefined") window.RICERCA = RICERCA;
