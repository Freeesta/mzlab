// @ts-strict
"use strict";
// Tools for the mass spectrum (Full Scan and MS2) and for the time axes. Classic script, loaded after scroll.js: it uses the globals of explore.js
// (E, Q, EH, M, css, fmt, draw, uiSave, ctl, big, dlx, info, shown, tabPanels, IC_DL).
//  - ruler: difference of m/z between two peaks (the program only subtracts; what the difference means is for the student)
//  - "Spectrum parameters": absolute / % axis, threshold and number of the m/z labels, decimals
//  - table of the peaks, ready for Excel (copy as TSV + HTML, or .xlsx)
//  - zoom history (Ctrl/Cmd+Z), whole view (Backspace), linked time axes, one-line description of the scan

const IC_RULER = '<svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><rect x="1.5" y="5" width="13" height="6" rx="1"/><path d="M4.5 5v2.4M7.5 5v3.2M10.5 5v2.4M13 5v1.6"/></svg>';
// linked chromatograms: two traces crossed by one cursor line (same zoom and cursor)
const IC_SYNC = '<svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1 6.5h2C4.5 6.5 4.5 2 6 2s1.5 4.5 3 4.5h6M1 14h2c1.5 0 1.5-4.5 3-4.5S7.5 14 9 14h6" stroke-width="1.2"/><path d="M11.5 1v14" stroke-width="1.8"/></svg>';

// y axis in % of the highest peak: p.rel unset (null) follows the level: % for MSn (level >= 2: the relative intensities of the fragments are what is compared),
// absolute for MS1; once the user toggles it, p.rel is a boolean and stays whatever the level, zoom or scan
const specRel = p => p.rel ?? (!p.uv && p.level >= 2);
const SPEC_DEF = { thr: 5, nlab: 10, dec: 1 };

// ---------------------------------------------------------------- ruler: p.meas = { ref: m/z | null, list: [{a, b}] }
// a measure belongs to one view of one spectrum: a new zoom of the m/z axis, another scan or another file/level cancels it
const measKey = p => JSON.stringify([p.zoom, p.r0, p.r1, p.k, p.level, p.si, p.prec, p.all]);
// the ruler is one undoable action (commands.js): the snapshot is p.meas and the state of the ruler button
COMMANDS.handler("spec.ruler", {
  read: p => JSON.stringify([p.meas || null, !!p.rul]),
  apply: (p, snap) => { const [m, r] = JSON.parse(snap); p.meas = m; p.rul = r; AZIONI.refresh({ view: p.type, p }); },
});
// the isotope simulation with the zoom it sets is one undoable action
COMMANDS.handler("spec.isotopes", {
  read: p => JSON.stringify([p.iso || null, p.zoom || null, p._isoKey || null]),
  apply: (p, snap) => { const [i, z, k] = JSON.parse(snap); p.iso = i; p.zoom = z; p._isoKey = k; },
});
function measClick(p, m) {
  COMMANDS.run("spec.ruler", p, () => {
    p.meas = p.meas || { ref: null, list: [], key: measKey(p) };
    if (p.meas.ref == null) p.meas.ref = m;
    // one more measure from the same reference
    else if (Math.abs(m - p.meas.ref) > (p._a && p._a.hrp ? 0.001 : 0.04)) p.meas.list.push({ a: p.meas.ref, b: m });
  });
  draw(p); uiSave();
}
function measSet(p, m) { COMMANDS.run("spec.ruler", p, () => { p.meas = p.meas || { ref: null, list: [], key: measKey(p) }; p.meas.ref = m; }); draw(p); uiSave(); }
const measAperta = p => !!p && p.type === "spec" && !!(p.meas || p.rul);
function measClear(p) { COMMANDS.run("spec.ruler", p, () => { p.meas = null; p.rul = false; AZIONI.refresh({ view: p.type, p }); }); draw(p); uiSave(); }
// Adduct exchanges between two peaks: the short symbol on the chart, the full form in the tooltip. One list for the spectrum ruler and the map (mappa.js).
const AD_PAIRS = /** @type {Record<string, [number, string, string][]>} */ ({
  positive: [[21.9819, "Na⁺/H⁺", "[M+Na]⁺ / [M+H]⁺"], [17.0265, "NH₄⁺/H⁺", "[M+NH₄]⁺ / [M+H]⁺"], [37.9559, "K⁺/H⁺", "[M+K]⁺ / [M+H]⁺"]],
  negative: [[35.9767, "[M+Cl]⁻/[M−H]⁻", "[M+Cl]⁻ / [M−H]⁻"], [45.9929, "[M+HCOO]⁻/[M−H]⁻", "[M+HCOO]⁻ / [M−H]⁻"]]
});
/** @param {number} dm difference in m/z @param {boolean} hr @param {string=} polarity "positive" | "negative" | unknown (then the positive list, as the map always did) */
function adductPair(dm, hr, polarity) {
  const v = Math.abs(dm), tol = hr ? 0.003 : 0.5, hit = (AD_PAIRS[polarity === "negative" ? "negative" : "positive"]).find(a => Math.abs(v - a[0]) <= tol);
  return hit ? { short: hit[1], full: hit[2] } : null;
}
const specPol = p => { const f = p._a && p._a.data && p._a.data[0] && p._a.data[0].f; return f ? f.polarity : undefined; };
// opens the sidebar tab of the neutral losses filtered on |dm|, or the adducts when dm is a usual adduct exchange
function dmOpen(dm, hr, polarity, losses) {
  const ad = !losses && !!adductPair(dm, hr, polarity), q = String(+Math.abs(dm).toFixed(hr ? 4 : 1));
  if (ad) CALCADD.showDelta(+Math.abs(dm).toFixed(hr ? 4 : 1));            // the Adducts tab, the differences open
  else if (window.BARRA) BARRA.setTab("losses", { q });
}
/** right click on the label of a measure: straight to the losses or adducts tab; true when the click was on a label */
function measCtx(p, px, py) {
  const l = (p._a && p._a.lbls || []).find(b => b.dm != null && px >= b.x && px <= b.x + b.w && py >= b.y && py <= b.y + b.h);
  if (l) dmOpen(l.dm, l.hr, specPol(p));
  return !!l;
}
// theoretical isotope pattern of a unit-resolution spectrum (red circles aligned on the nearest observed peak); pat = the peaks of api/ion_pattern; returns the legend note
function drawIsoUnit(/** @type {any} */ p, /** @type {any} */ g, /** @type {any} */ X, /** @type {any} */ Y, /** @type {any} */ d0, /** @type {number} */ ymax, /** @type {number} */ W, /** @type {any} */ M, /** @type {Bag[]} */ pat) {
  const top = pat.reduce((/** @type {Bag} */ a, /** @type {Bag} */ b) => (b.rel > a.rel ? b : a));
  /** @type {any} */ let obs = null; d0.mz.forEach((/** @type {number} */ m, /** @type {number} */ j) => { if (Math.abs(m - top.mz) <= 1.5 && d0.y[j] > 0 && (!obs || d0.y[j] > obs.y)) obs = { m, y: d0.y[j] }; });
  if (obs) {                                         // profile data: several points per peak -> use the centroid of the peak (+-0.5 Da)
    let sw = 0, sm = 0; d0.mz.forEach((/** @type {number} */ m, /** @type {number} */ j) => { if (Math.abs(m - obs.m) <= 0.5 && d0.y[j] > 0) { sw += d0.y[j]; sm += m * d0.y[j]; } });
    if (sw > 0) obs.c = sm / sw;
  }
  const shift = obs ? (obs.c ?? obs.m) - top.mz : 0, h = obs ? obs.y : ymax / 1.12 * 0.9;
  g.save(); g.strokeStyle = g.fillStyle = "#d62728"; g.lineWidth = 1.5;
  for (const r of pat) {
    const px = X(r.mz + shift) + 3, py = Y(h * r.rel / 100); if (px < M.l || px > W - M.r) continue;
    g.setLineDash([3, 2]); g.beginPath(); g.moveTo(px, Y(0)); g.lineTo(px, py); g.stroke(); g.setLineDash([]);
    g.beginPath(); g.arc(px, py, 3.5, 0, 7); g.stroke();
    if (r.rel >= 1) { g.font = fpx(12); g.textAlign = "left"; g.fillText((r.off ? "M+" + r.off : "M") + " " + (r.rel < 10 ? r.rel.toFixed(1) : Math.round(r.rel)) + "%", px + 5, py - 4); }
  }
  g.restore(); g.font = fpx(12);
  return `<span><i style="background:#d62728"></i>${I18N.t("iso.note", { formula: fmtFormula(p.iso.formula), adduct: fmtAdduct(p.iso.ad), align: obs ? I18N.t("iso.align", { mz: (obs.c ?? obs.m).toFixed(mzd(p, p.level)), shift: Math.abs(shift) >= 0.05 ? I18N.t("iso.shift", { v: (shift > 0 ? "+" : "") + shift.toFixed(1) }) : "" }) : I18N.t("iso.noPeak", { mz: top.mz.toFixed(mzd(p)) }) })}</span>`;
}
function drawMeas(p, g, X, Y, W) {
  const m = p.meas; if (!m || p._exp && false) return;
  // zoom or scan changed: the measure is cancelled
  if (m.key == null) m.key = measKey(p); else if (m.key !== measKey(p)) { p.meas = null; return; }
  const ac = ecss("--accent"), x0 = M.l, x1 = W - M.r, hr = !!(p._a && p._a.hrp), lh = 13 * fz();
  g.save(); g.beginPath(); g.rect(x0, M.t - 1, x1 - x0, 400); g.clip();
  g.strokeStyle = g.fillStyle = ac; g.lineWidth = 1; g.font = fpx(12); g.textAlign = "center";
  const refIn = m.ref != null && X(m.ref) >= x0 && X(m.ref) <= x1, refW = g.measureText("rif.").width;
  // the labels of the peaks (already drawn) keep their place; the ruler looks for free ones
  const items = m.list.map((/** @type {Record<string, any>} */ q) => {
    const dd = Math.abs(q.b - q.a), ap = adductPair(dd, hr, specPol(p));
    const num = dd.toFixed(hr ? p._a.dec : 1) + (hr ? ` (${(dd * 1000).toFixed(1)} mDa)` : "");
    // «m/z» is a symbol of a quantity: italic, with the Δ and the number upright
    /** @type {[string, string][]} */ const parts = ap ? [[ap.short, ""]] : [["Δ", ""], ["m/z", "italic "], [" " + num, ""]];
    const ws = parts.map(([t, st]) => { g.font = fpx(12, st); return g.measureText(t).width; });
    return { q, dd, ap, num, parts, ws, w: ws.reduce((u, v) => u + v, 0) };
  });
  g.font = fpx(12);
  const obs = (p._a.lbls || []).filter((/** @type {Record<string, any>} */ l) => l.m != null).map((/** @type {Record<string, any>} */ l) => ({ x: l.x, y: l.y, w: l.w, h: l.h }));
  const L = RIGHELLO.layout({ obs, x0, x1, top: M.t, base: Y(0), lh, ref: refIn ? { x: X(m.ref), w: refW } : null, items: items.map(it => ({ xa: X(it.q.a), xb: X(it.q.b), w: it.w })) });
  const vert = (/** @type {number} */ x, /** @type {[number, number][]} */ segs) => { g.beginPath(); for (const [a, b] of segs) { g.moveTo(x, a); g.lineTo(x, b); } g.stroke(); };
  if (refIn && L.ref) {
    g.setLineDash([4, 3]); vert(X(m.ref), RIGHELLO.pieces(X(m.ref), M.t + 2, Y(0), obs)); g.setLineDash([]);
    g.textAlign = "left"; g.fillText("rif.", L.ref.x, L.ref.y);
  }
  items.forEach((it, i) => {
    const q = it.q, xa = X(q.a), xb = X(q.b), { y, bx, va, vb } = L.items[i];
    g.setLineDash([2, 3]); g.globalAlpha = .55; vert(xa, va); vert(xb, vb); g.setLineDash([]); g.globalAlpha = 1;
    g.lineWidth = 1.4; g.beginPath(); g.moveTo(xa, y - 4); g.lineTo(xa, y + 4); g.moveTo(xa, y); g.lineTo(xb, y); g.moveTo(xb, y - 4); g.lineTo(xb, y + 4); g.stroke(); g.lineWidth = 1;
    let cx = bx; g.textAlign = "left"; g.lineJoin = "round";
    it.parts.forEach(([t, st], j) => { g.font = fpx(12, st); g.lineWidth = 3; g.strokeStyle = ecss("--panel"); g.strokeText(t, cx, y - 5); g.fillStyle = ac; g.fillText(t, cx, y - 5); cx += it.ws[j]; });
    g.font = fpx(12); g.strokeStyle = ac; g.lineWidth = 1;
    // the label is a target of the hover box and of the right click (eventi.js)
    const fv = `<i>m/z</i> ${it.num}`;
    (p._a.lbls = p._a.lbls || []).push({ x: bx - 3, y: y - 5 - 13 * fz(), w: it.w + 6, h: 5 + 13 * fz(), dm: it.dd, ap: it.ap, hr, tip: it.ap ? `<b>${it.ap.full}</b> · Δ${fv}<div class="sm">${I18N.t("spec.dm.tip.ad")}</div>` : `Δ${fv}<div class="sm">${I18N.t("spec.dm.tip.ls")}</div>` });
  });
  g.restore();
}
// a click on the spectrum (no drag): the ruler picks the nearest visible label, else the nearest peak
function specClick(p, px, py) {
  if (p.uv) return;
  if (window.XICBTN && XICBTN.click(p, px, py)) return;
  if (!p._a || !p._a.snap) return;
  if (!(p.rul || (p.meas && p.meas.ref != null))) { if (window.PEAKINFO) PEAKINFO.click(p, px, py); return; }      // no ruler: a click on a peak pins or removes its label
  // the m/z labels are the targets (start and end alike): the nearest one within 34 px, whatever the height of the click
  /** @type {any} */ let lb = null, bd = 34;
  (p._a.lbls || []).forEach(l => { if (l.m == null) return; const d = Math.abs(l.x + l.w / 2 - px); if (d < bd) { bd = d; lb = l; } });
  if (lb) { measClick(p, lb.m); return; }
  const s = p._a.snap(px); if (s) measClick(p, s.m);
}
function measMenu(p, m) {                          // entries of the right-click menu of the spectrum
  const out = [{ label: I18N.t("spec.measure"), fn: () => measSet(p, m) }];
  if (p.meas && p.meas.list.length) p.meas.list.slice(-3).forEach(q => {
    const d = Math.abs(q.b - q.a).toFixed(p._a && p._a.hrp ? Math.min(4, p._a.dec) : 1);
    out.push({
      label: I18N.t("spec.measure.toLosses", { d }),
      tip: I18N.t("spec.measure.toLosses.tip"),
      fn: () => dmOpen(Math.abs(q.b - q.a), !!(p._a && p._a.hrp), specPol(p), true)
    });
  });
  if (p.meas) out.push({ label: I18N.t("spec.measure.clear"), fn: () => measClear(p) });
  return out;
}

// ---------------------------------------------------------------- parameters of the spectrum
function specParams(p, btn) {
  const old = p.el.querySelector(".sp-pop"); if (old) { old.remove(); return; }
  const pop = document.createElement("div"); pop.className = "sp-pop";
  const cur = { rel: specRel(p), thr: p.thr ?? SPEC_DEF.thr, nlab: p.nlab ?? SPEC_DEF.nlab, dec: p.dec ?? (p._a ? p._a.dec : SPEC_DEF.dec) };
  pop.innerHTML = `<label title="${I18N.t("spec.par.thr.title")}">${I18N.t("spec.par.thr", { input: `<input data-s="thr" data-num="0:100" value="${cur.thr}">` })}</label>
    <label title="${I18N.t("spec.par.nlab.title")}">${I18N.t("spec.par.nlab", { input: `<input data-s="nlab" data-num="1:60 i" value="${cur.nlab}">` })}</label>
    <label>${I18N.t("spec.par.dec", { select: `<select data-s="dec">${(p._a && p._a.hrp ? [0, 1, 2, 3, 4, 5] : [0, 1, 2]).map(n => `<option ${cur.dec === n ? "selected" : ""}>${n}</option>`).join("")}</select>` })}</label>
    ${(p._a && p._a.data || []).some(x => x.d.pmz) ? `<label title="${I18N.t("spec.par.sticks.title")}">${I18N.t("spec.par.sticks", { select: `<select data-s="sticks"><option value="0" ${p.sticks ? "" : "selected"}>${I18N.t("spec.par.sticks.profile")}</option><option value="1" ${p.sticks ? "selected" : ""}>${I18N.t("spec.par.sticks.sticks")}</option></select>` })}</label>` : ""}
    <label title="${I18N.t("disp.dots.title")}"><input data-s="dots" type="checkbox" ${p.dots ? "checked" : ""}> ${I18N.t("disp.dots")}</label>
    <button data-s="reset" title="${I18N.t("spec.par.reset.title")}">${I18N.t("spec.par.reset")}</button>`;
  const pr = p.el.getBoundingClientRect(), br = btn.getBoundingClientRect();
  p.el.appendChild(pop); pop.style.left = Math.max(4, Math.min(br.left - pr.left, p.el.clientWidth - pop.offsetWidth - 6)) + "px"; pop.style.top = br.bottom - pr.top + 4 + "px";
  const apply = () => { draw(p); uiSave(); };
  pop.querySelectorAll("[data-s]").forEach(x => {
    const k = x.dataset.s;
    if (k === "reset") x.onclick = () => { COMMANDS.run("spec.display", p, () => { p.sticks = false; p.dots = false; p.thr = SPEC_DEF.thr; p.nlab = SPEC_DEF.nlab; p.dec = null; }); pop.remove(); specParams(p, btn); apply(); };
    else x.onchange = () => {
      COMMANDS.run("spec.display", p, () => {
        if (k === "sticks") p.sticks = x.value === "1";
        else if (k === "dots") p.dots = x.checked;
        else p[k] = Math.max(k === "nlab" ? 1 : 0, Math.min(k === "thr" ? 100 : k === "nlab" ? 60 : 5, Math.round(numIt(x.value) || 0)));
      });
      apply();
    };
  });
  closeOutside(pop, e => btn.contains(e.target), undefined, true);
}

// ---------------------------------------------------------------- linked time axes: the panels with the chain on share the interval of time
function syncT(p) {
  const key = JSON.stringify(p.zoom || null); if (p._zs === key) return; p._zs = key;
  if (fsPanel()) return;                                         // full screen: the other panels keep their zoom
  tabPanels().filter(q => q !== p && q.tl && q.type !== "spec" && q.type !== "map" && JSON.stringify(q.zoom || null) !== key)
    .forEach(q => { q.zoom = p.zoom ? [...p.zoom] : null; q._zs = key; draw(q); });
}
function toggleTl(p) {
  p.tl = !p.tl; AZIONI.refresh({ view: p.type, p });
  if (p.tl) { const o = tabPanels().find(q => q !== p && q.tl && q.type !== "spec" && q.type !== "map"); if (o) { p.zoom = o.zoom ? [...o.zoom] : null; p._zs = JSON.stringify(p.zoom || null); draw(p); } }
  uiSave();
}

// ---------------------------------------------------------------- the isolation window of the MS2 shown
// One MS2 scan: a light band over its isolation window and a dashed line on its precursor, read from `/api/scan` (the engine's answer, cached by
// file and scan). More than one scan (an average): no band, the windows may differ.
const WIN_CACHE = /** @type {Map<string, Bag | null>} */ (new Map());
/** @param {Bag} p @param {CanvasRenderingContext2D} g @param {(v: number) => number} X @param {Bag} d0 @param {Bag} f @param {number} H */
function drawWindow(p, g, X, d0, f, H) {
  p._win = null;
  if (!(p.level > 1) || d0.scans !== 1 || d0.sid == null || !f) return;
  const key = f.k + "|" + d0.sid;
  let j = d0.scan || WIN_CACHE.get(key);
  if (j === undefined) {
    WIN_CACHE.set(key, null);
    J(`api/scan?k=${f.k}&sid=${d0.sid}` + (window.HR ? HR.q() : "")).then((/** @type {Bag} */ r) => { WIN_CACHE.set(key, r); draw(p); }, () => {});
    return;
  }
  if (!j || j.lo == null || j.hi == null) return;
  p._win = j;
  const a = p._a, x0 = Math.max(j.lo, a.x0), x1 = Math.min(j.hi, a.x1);
  g.save();
  if (x1 > x0) { g.globalAlpha = 0.12; g.fillStyle = ecss("--accent"); g.fillRect(X(x0), M.t, Math.max(1, X(x1) - X(x0)), H - M.b - M.t); }
  g.restore();
  if (j.lo > a.x1 || j.hi < a.x0) {          // the window is outside the view: a mark on the edge that points to it, with its limits
    const right = j.lo > a.x1, t = (right ? "" : "◀ ") + j.lo + "–" + j.hi + (right ? " ▶" : "");
    g.save(); g.font = fpx(10); g.fillStyle = ecss("--accent"); g.textAlign = right ? "right" : "left"; g.fillText(t, right ? X(a.x1) - 4 : X(a.x0) + 4, M.t + 12); g.restore();
  }
  if (!f.dda && j.prec != null && j.prec >= a.x0 && j.prec <= a.x1) {          // a DDA panel draws its precursor line itself (dda-marcatori.js)
    g.save(); g.strokeStyle = ecss("--accent"); g.lineWidth = 1; g.setLineDash([4, 3]); g.beginPath(); g.moveTo(X(j.prec), H - M.b); g.lineTo(X(j.prec), M.t); g.stroke(); g.restore();
  }
}

// ---------------------------------------------------------------- one line under the spectrum: which scan it is
function scanLine(p, data, d0) {
  // only what the title does not say: which scan(s), and for MSn the collision energy (the title already names the precursor)
  const f = data[0].f, parts = [], i = p.si != null ? p.si : d0.i0, n = d0.n;
  parts.push(d0.scans === 1 && i != null ? I18N.t("spec.scanLine.one", { i: i + 1, of: n ? "/" + n : "" }) : I18N.t("spec.scanLine.avg", { n: d0.scans }));
  if (p.level > 1) { const ce = p.prec != null ? ((f.ms2_exps || []).find(x => Math.abs(x.prec - p.prec) < 0.6) || {}).ce : null; if (ce != null) parts.push(I18N.t("spec.scanLine.ce", { ce })); }
  const w = p._win; if (w) parts.push(I18N.t("spec.scanLine.win", { lo: w.lo, hi: w.hi }));
  return parts.join(" · ");
}

// ---------------------------------------------------------------- actions of the right-click menu of the spectrum (registry actions/1, azioni.js)
// c = { view: "spec", p, a: p._a, m: the picked m/z or null, has, lab: m/z as text, e: the event, px, py, pol }; the modules add theirs (dda.js, liste.js, libreria.js…)
/** @typedef {{ view: string, p: any, a: any, m: number, has: boolean, lab: string, e: any, px: number, py: number, pol: any }} CtxSpec */
(() => {
  const S = ["spec"], T = I18N.t.bind(I18N);
  /** @param {any} o */
  const reg = o => AZIONI.register({ views: S, ...o });
  reg({ id: "spec.copy", group: "value", available: /** @param {any} c */ c => c.has,
    name: () => T("ctx.spec.copy"), aria: /** @param {any} c */ c => T("ctx.spec.copy.aria", { mz: c.lab }), run: /** @param {any} c */ c => { clipboardCopy({ "text/plain": c.lab }).catch(() => { /* clipboard unavailable */ }); } });
  // low resolution: the product-ion spectrum of a precursor peak of the Full Scan
  reg({ id: "spec.extractMs2", group: "xic", visible: /** @param {any} c */ c => c.p.level === 1 && !c.a?.hrp && typeof ms2Exps === "function" && ms2Exps().length > 0, available: /** @param {any} c */ c => c.has && !!ms2OfPeak(c.p, c.m), name: () => T("ctx.spec.extractMs2"), aria: /** @param {any} c */ c => T("ctx.spec.extractMs2.aria", { mz: c.lab }),
    run: /** @param {any} c */ c => { const e2 = ms2OfPeak(c.p, c.m); if (e2) extractMs2(c.p, e2); } });
  reg({ id: "spec.xic", group: "xic", shortcut: { key: "x", where: "chart", label: "scorc.xic" }, available: /** @param {any} c */ c => c.has, name: /** @param {any} c */ c => T("ctx.spec.xic", { mz: c.lab }), run: /** @param {any} c */ c => xicDirect(c.m, c.p) });
  // the double click on a peak: its MS2 when a scan of that precursor exists (tolerance of the Banco in HR, 0.6 in unit resolution), otherwise its XIC (not a menu entry)
  reg({ id: "spec.peak", group: "xic", menu: false, shortcut: { key: "Enter", where: "chart", label: "scorc.picco" }, available: /** @param {any} c */ c => !!c.has, doubleClick: /** @param {any} c */ c => !!c.has, doubleClickOrder: 6, run: /** @param {any} c */ c => {
    const id = c.a?.hrp ? "spec.ms2" : "spec.extractMs2", a = AZIONI.get(id);
    if (a && AZIONI.ready(a, c)) AZIONI.run(id, c); else AZIONI.run("spec.xic", c);
  } });
  // the m/z on an XIC already open: one row per XIC, or one row that lists them when they are more than 3
  reg({ id: "spec.overlay", group: "xic", rows: /** @param {any} c */ c => {
    const xs = tabPanels().filter(q => q.type === "xic"), tip = T("ctx.spec.overlay.tip");
    /** @param {any} q */
    const ov = q => ({ name: T("ctx.spec.overlay", { name: xicName(q), n: q.num || "?" }), tip, dim: !c.has, run: () => xicDirect(c.m, c.p, q) });
    if (xs.length > 3) return [{ name: T("ctx.spec.overlayMany"), tip, dim: !c.has, run: () => menu({ preventDefault() {}, clientX: c.e.clientX, clientY: c.e.clientY }, xs.map(ov).map(o => ({ label: o.name, tip, fn: o.run }))) }];
    return xs.map(ov);
  } });
  reg({ id: "spec.measure", group: "tools", rows: /** @param {any} c */ c => measMenu(c.p, c.m).map((o, i) => ({ name: o.label, tip: o.tip, dim: i === 0 && !c.has, run: o.fn })) });
  // the m/z in the Lists panel (contaminants and other lists), with the polarity and resolution of the spectrum
  reg({ id: "spec.cont", group: "cont", order: 0, visible: () => !!window.BARRA, available: /** @param {any} c */ c => c.has, name: () => T("ctx.spec.cont"), aria: /** @param {any} c */ c => T("ctx.spec.cont.aria", { mz: c.lab }),
    run: /** @param {any} c */ c => { if (window.LISTE) LISTE.open({ mz: c.m, polarity: c.pol, hr: !!c.a?.hrp }); } });
  reg({ id: "spec.annotate", group: "tools", available: /** @param {any} c */ c => c.has, name: () => T("ctx.spec.annotate"),
    run: /** @param {any} c */ async c => { const v = await ask(T("ctx.spec.annotate.prompt", { mz: c.lab }), ""); if (v) { COMMANDS.run("spec.annotation", c.p, () => c.p.anns.push({ x: c.m, text: v })); draw(c.p); } } });
  reg({ id: "spec.iso", group: "tools", name: () => T("ctx.spec.iso"), run: /** @param {any} c */ c => isoAsk(c.p) });
  reg({ id: "spec.isoRes", group: "tools", visible: /** @param {any} c */ c => !!window.HR && !!c.a?.hrp, available: /** @param {any} c */ c => !!c.p.iso, name: () => T("ctx.spec.isoRes"), run: /** @param {any} c */ c => isoRes(c.p) });
  reg({ id: "spec.isoOff", group: "tools", available: /** @param {any} c */ c => !!c.p.iso, name: () => T("ctx.spec.isoOff"), run: /** @param {any} c */ c => { COMMANDS.run("spec.isotopes", c.p, () => { c.p.iso = null; }); draw(c.p); } });
  // a spectrum that follows its chromatogram can be frozen; a frozen one can follow it again
  /** @param {any} p */
  const srcOf = p => p.src && E.panels.find(q => q.id === p.src && q.el);
  // the double click on a spectrum that is not zoomed: the whole spectrum, free axes, no measures (not a menu entry)
  reg({ id: "spec.full", group: "zoom", menu: false, doubleClick: () => true, doubleClickOrder: 9, run: /** @param {any} c */ c => {
    const p = c.p; pushZh(p); p.lock = null;       // the zoom step keeps the ruler of the view (meas, rul): the undo brings it back
    if (p.meas || p.rul) { p.meas = null; p.rul = false; AZIONI.refresh({ view: p.type, p }); }
    p.zoom = null; p.zoomY = null; p.sel = null; draw(p);
  } });
  reg({ id: "spec.freeze", views: ["spec", "uv"], group: "link", order: 2, visible: /** @param {any} c */ c => !!c.p.link, name: () => T("ctx.spec.freeze"), run: /** @param {any} c */ c => { spLinkFreeze(c.p); uiSave(); } });
  reg({ id: "spec.relink", views: ["spec", "uv"], group: "link", order: 2, visible: /** @param {any} c */ c => !c.p.link && !!srcOf(c.p), name: () => T("ctx.spec.relink"), run: /** @param {any} c */ c => { const s = srcOf(c.p); if (s) spLinkFollow(c.p, s); } });
})();
// «Isotopic pattern…»: the formula (with its charge, or with the adduct) whose pattern is drawn over the spectrum, zoomed on it
/** @param {any} p */
async function isoAsk(p) {
  await Promise.all([loadScript("ask-suggerisci.js"), loadScript("liste-nomi.js")]);
  const a = p._a, sug = { rows: (/** @type {string} */ q) => LISTENOMI.suggest(q), text: (/** @type {Bag} */ r) => r.formula + " " + (r.adduct || defAdduct(a.data.map(/** @param {any} x */ x => x.f))), ready: () => LISTE.ready() };
  const v = await ask(I18N.t("ctx.spec.iso.prompt", { adduct: EH(defAdduct(a.data.map(/** @param {any} x */ x => x.f))) }), p.iso ? p.iso.formula + " " + p.iso.ad : "", { suggest: sug, tip: I18N.t("ctx.spec.iso.tip") });
  if (!v) return;
  // a name of the list written in full (a pick not made) is read like the pick: its formula, the adduct of the text or of the list
  const nm = await LISTE.ready().then(() => LISTENOMI.byName(v), () => null);
  const mm = nm ? [v, nm.formula, nm.adduct || undefined] : v.match(/^\s*(\S+)\s*(\[.*\].*)?$/) || [v, v.trim(), undefined];      // neither a name nor «formula [adduct]»: the engine reads it and gives its usual error
  let ftxt = mm[1], adt = mm[2];
  // a formula written with its charge (C10H14N+, as copied from the drawing): the ion as it is, no proton added
  const chg = ftxt.match(/^(.+?)([+\-−])$/);
  if (chg) { ftxt = chg[1]; if (!adt) adt = chg[2] === "+" ? "[M]+" : "[M]-"; }
  try { const r = await getFormula(ftxt, ""), ad = (adt || defAdduct(a.data.map(/** @param {any} x */ x => x.f))).trim();
    const pat = (await QQQRef.unitIon(r.formula, ad)).peaks.map((/** @type {Bag} */ q) => ({ ...q, rel: q.abundance_pct }));
    COMMANDS.run("spec.isotopes", p, () => {
      p.iso = { formula: r.formula, ad };
      // zoom on the pattern (double click: whole spectrum); a later change of zoom switches the simulation off
      p.zoom = [pat[0].mz - 4, pat[pat.length - 1].mz + 4]; p._isoKey = JSON.stringify(p.zoom);
    });
    draw(p); }
  catch (e) { info(I18N.t("ctx.spec.iso.fail", { message: EH(/** @type {any} */ (e).message) })); }
}
// «Resolution of the pattern…» (high resolution): a number or «auto»
/** @param {any} p */
async function isoRes(p) {
  const v = await ask(I18N.t("ctx.spec.isoRes.prompt"), p.iso.R != null ? String(p.iso.R) : "auto");
  if (v == null) return; const t = String(v).trim().replace(",", ".");
  if (t === "auto") COMMANDS.run("spec.isotopes", p, () => { delete p.iso.R; });
  else { const r = parseFloat(t); if (!(r >= 0)) { info(I18N.t("ctx.spec.isoRes.number")); return; } COMMANDS.run("spec.isotopes", p, () => { p.iso.R = r; }); }
  draw(p);
}
