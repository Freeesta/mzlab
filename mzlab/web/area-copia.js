// @ts-strict
// Area label of an integration ("A = 1.234E+05"): a click on it, or «Copia valore» in the context menu, puts the area on the clipboard at the precision of
// the CSV (1.23456E+05, so it pastes into Excel). A small «Copiato!» (aria-live, a DOM element: never in a PNG/PDF) sits by the pointer and fades after 1.2 s;
// a refused clipboard says so in the same place. `put` serves the other copyable values too (the cells of the «Manual integrations» table).
// The label boxes (p._a.lbls, with `copy` and `int`) come from grafici.js; a press on one is taken here, before the chart starts a drag or moves the cursor.
/** @typedef {Record<string, any>} Bag */
const hit = (/** @type {Bag} */ p, /** @type {number} */ px, /** @type {number} */ py) => (p._a?.lbls || []).find((/** @type {Bag} */ b) => b.copy != null && px >= b.x && px <= b.x + b.w && py >= b.y && py <= b.y + b.h);
// the label for the menu and the keyboard: under the pointer, else of the integration at the time x, else the selected peak
const target = (/** @type {Bag} */ p, /** @type {number} */ x, /** @type {number} */ px, /** @type {number} */ py) => {
  const l = hit(p, px, py); if (l) return l;
  const it = p.ints.find((/** @type {Bag} */ i) => x >= iLo(i) && x <= iHi(i)) || p.ints.find((/** @type {Bag} */ i) => i.id === p.isel);
  return it ? (p._a?.lbls || []).find((/** @type {Bag} */ b) => b.int === it && b.copy != null) : undefined;
};
/** @type {number | undefined} */ let tm;
// the notice at a point of the window (client pixels): «Copiato!» or the honest failure, 1.2 s then a 150 ms fade; a new copy restarts it
function notice(/** @type {number} */ x, /** @type {number} */ y, /** @type {boolean} */ ok) {
  let n = /** @type {HTMLElement | null} */ (document.querySelector(".areacopied"));
  if (!n) { n = document.createElement("div"); n.className = "areacopied"; n.setAttribute("role", "status"); n.setAttribute("aria-live", "polite"); }
  const host = document.querySelector("dialog[open]") || document.body; if (n.parentElement !== host) host.appendChild(n);      // inside an open modal dialog: the top layer is the only place above it
  const el = n; el.textContent = ""; el.classList.remove("show"); el.classList.toggle("bad", !ok);
  el.style.left = Math.max(40, Math.min(innerWidth - 40, x)) + "px"; el.style.top = Math.min(innerHeight - 24, y + 14) + "px";
  setTimeout(() => { el.textContent = I18N.t(ok ? "int.copy.done" : "bn.noClip"); el.classList.add("show"); }, 20);      // text set after the clear: a screen reader announces every copy
  clearTimeout(tm); tm = window.setTimeout(() => el.classList.remove("show"), 1200);
}
// puts a text on the clipboard (called in the click or key handler: Safari asks for the gesture) and says how it went at (x, y)
async function put(/** @type {string} */ text, /** @type {number} */ x, /** @type {number} */ y) {
  let ok = true; try { await clipboardCopy({ "text/plain": text }); } catch (_) { ok = false; }
  notice(x, y, ok); return ok;
}
// a label: by the pointer when there is one, else under the label
function copy(/** @type {Bag} */ p, /** @type {Bag} */ l, /** @type {number[] | null} */ at = null) {
  const r = p.cv.getBoundingClientRect();
  return put(l.copy, at ? at[0] : r.left + l.x + l.w / 2, at ? at[1] : r.top + l.y + l.h);
}
/** @type {{ p: Bag, l: Bag, x: number, y: number } | null} */ let down = null;
const where = (/** @type {MouseEvent} */ e, /** @type {Bag} */ p) => { const r = p.cv.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
const panelOf = (/** @type {EventTarget | null} */ t) => (t instanceof HTMLCanvasElement ? E.panels.find((/** @type {Bag} */ q) => q.cv === t) : undefined);
// a press on a label starts a copy; a press that moves more than TAP px was a drag and copies nothing, one that stays (a tap with a tremor) still does
const TAP = 5;
document.addEventListener("mousedown", e => {
  down = null; const p = e.button === 0 && !e.shiftKey ? panelOf(e.target) : undefined; if (!p) return;
  const [px, py] = where(e, p), l = hit(p, px, py); if (!l) return;
  down = { p, l, x: e.clientX, y: e.clientY };
  if (p.ints.some((/** @type {Bag} */ i) => Math.abs(p._a.X(i.a) - px) < 6 || Math.abs(p._a.X(i.b) - px) < 6)) return;   // a border under the label still drags (eventi.js edgeAt); a click without movement copies too
  if (l.int?.id !== p._intCur) p._intCur = null; e.stopPropagation(); front(p.el); setActive(p);                  // no drag, no cursor move, no selection change; the panel still comes forward
}, true);
document.addEventListener("mouseup", e => {
  const d = down; down = null; if (!d || Math.hypot(e.clientX - d.x, e.clientY - d.y) > TAP) return;
  const [px, py] = where(e, d.p); const l = hit(d.p, px, py) || d.l;      // the label may have been redrawn (new object) or the pointer slid off its box: the one pressed is copied
  copy(d.p, l, [e.clientX, e.clientY]);
}, true);
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "int.copyArea", group: "tools", order: 0, views: ["chrom", "xic", "mrm"],
  visible: (/** @type {Bag} */ c) => !!target(c.p, c.x, c.px, c.py), name: () => I18N.t("int.copy.menu"),
  run: (/** @type {Bag} */ c) => { const l = target(c.p, c.x, c.px, c.py); if (l) copy(c.p, l); } });
// A history is a record of committed results. Never include the trace, sample names, file paths, annotations or a live measurement.
const fields = (/** @type {Bag} */ o, /** @type {string} */ keys) =>
  Object.fromEntries(keys.split(" ").filter(k => o && Object.hasOwn(o, k)).map(k => [k, o[k]]));
function measurement(/** @type {Bag} */ r) {
  return { ...fields(r, "a b area below height rt base bl bm zero lvl st splits nz"),
    snap: r.snap && fields(r.snap, "a b"), my: r.my && fields(r.my, "a b"),
    auto: r.auto && fields(r.auto, "half half_auto valley sn_min split baseline noise sn end0 end1 b0 b1 clamp0 clamp1 area below area_zero tail") };
}
function historyDocument(/** @type {Bag} */ h) {
  const o = h.original, m = h.metadata;
  if (!m?.method || !Array.isArray(m.checks) || !h.revisions.every((/** @type {Bag} */ r, /** @type {number} */ i) => {
    if (!r || typeof r.at !== "string" || !Number.isFinite(Date.parse(r.at))) return false;
    if (!i || r.action === "restore") return !r.result;
    const v = r.result;
    return ["manual", "recalculate"].includes(r.action) && v?.id === o.id && v.key === o.key && v.k === o.k && v.ion === o.ion &&
      Number.isFinite(v.a) && Number.isFinite(v.b) && v.a < v.b && Number.isFinite(v.area);
  })) return null;
  return { format: "peak-history/1", source: h.source, route: h.route, id: o.id, key: o.key,
    metadata: { ...fields(m, "engine version commit search unit noise indices state"),
      method: fields(m.method, "half half_auto valley sn min_pts despike split baseline noise min_half max_fwhm max_asym"),
      checks: m.checks.map((/** @type {Bag} */ v) => fields(v, "name value limit op pass")) },
    original: measurement(o), revisions: h.revisions.map((/** @type {Bag} */ r) => ({ action: r.action, at: r.at,
      details: fields(r.details, "gesture mode depthPercent"), result: r.result ? measurement(r.result) : undefined })) };
}
// Bind the menu row to this peak and history. Re-resolving the pointer alone could export a replacement after undo.
function historyTarget(/** @type {Bag} */ c) {
  // Shift+F10 places the menu halfway down the chart. A label there can belong to a different peak.
  const p = c.p, it = target(p, c.x, c.e?.kbd ? NaN : c.px, c.py)?.int, h = it?.peakHistory;
  return !p._cmp && !p._split && h?.version === 1 && h.route === "lr" && h.original && !it.fol && !it.none &&
    p.ints.includes(it) && /^[a-f0-9]{64}$/i.test(h.source) && E.files[it.k]?.sha256 === h.source ? it : null;
}
function historyRows(/** @type {Bag} */ c) {
  const it = historyTarget(c); if (!it) return [];
  const h = it.peakHistory, f = E.files[it.k], G = /** @type {any} */ (window);
  return [{ name: I18N.t("int.history.menu"), run: async () => {
    const { originalOf } = await import("./integra-originale.js");
    if (!E.panels.includes(c.p) || historyTarget(c) !== it || E.files[it.k] !== f || it.peakHistory !== h) return G.nearMsg(I18N.t("int.restore.stale"));
    const doc = originalOf(it, f.sha256) && historyDocument(h);
    if (!doc) return G.nearMsg(I18N.t("int.restore.unavailable"));
    return G.dl("peak-history.json", JSON.stringify(doc, null, 2) + "\n", "application/json");
  } }];
}
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "int.exportHistory", group: "tools", order: 0, views: ["chrom", "xic", "mrm"],
  iconKey: "save", visible: (/** @type {Bag} */ c) => !!historyTarget(c), rows: historyRows });
// the baseline of the integration under the pointer or selected (key B): its dialog in integra-base.js, loaded on demand
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "int.baseline", group: "tools", order: 0, views: ["chrom", "xic", "mrm"], shortcut: { key: "b", where: "chart", label: "scorc.base" },
  visible: (/** @type {Bag} */ c) => !!target(c.p, c.x, c.px, c.py), name: () => I18N.t("int.base.menu"),
  run: (/** @type {Bag} */ c) => { const l = target(c.p, c.x, c.px, c.py); if (l) loadScript("integra-base.js").then(() => INTBASE.open(c.p, l.int)); } });
// «Automatic integration in all panels»: one command for every chromatogram, XIC and MRM panel (palette; the per-panel tool is the I button). One undo step.
const tracePanels = () => tabPanels().filter((/** @type {Bag} */ q) => ["chrom", "xic", "mrm"].includes(q.type) && q._mode);
const allAuto = () => { const l = tracePanels(); return l.length > 0 && l.every((/** @type {Bag} */ q) => q.imode === "auto"); };
// the tool of a panel through its own switch (cursor, buttons, overlay), which toggles: leave the current tool first
const setMode = (/** @type {Bag} */ q, /** @type {string | null} */ m) => { if ((q.imode || null) === m) return; if (m) { q.imode = null; q._mode(m); } else q._mode(q.imode); };
if (typeof COMMANDS !== "undefined") COMMANDS.handler("peaks.modeAll", {
  read: () => JSON.stringify(tracePanels().map((/** @type {Bag} */ q) => [q.id, q.imode || null])),
  apply: (_p, snap) => { const was = new Map(JSON.parse(snap)); tracePanels().forEach((/** @type {Bag} */ q) => { if (was.has(q.id)) setMode(q, /** @type {string | null} */ (was.get(q.id))); }); },
});
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "peaks.modeAll", group: "disp", order: 7, menu: false, views: ["chrom", "xic", "mrm"], iconKey: "area",
  name: () => I18N.t(allAuto() ? "int.all.off" : "int.all.on"), available: () => tracePanels().length > 0,
  run: () => { const off = allAuto(); COMMANDS.run("peaks.modeAll", COMMANDS.GLOBAL, () => tracePanels().forEach((/** @type {Bag} */ q) => setMode(q, off ? null : "auto"))); } });
// «Copy peak list»: the integrated peaks as tab-separated text, like the button of the table; grey with the reason when the chart has none (pulsanti-grigi)
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "chrom.copyList", group: "copy", order: 0, views: ["chrom", "xic", "mrm"],
  name: () => I18N.t("int.copyList.menu"), tip: () => I18N.t("int.copyList.tip"), needs: (/** @type {Bag} */ c) => (c.p.ints && c.p.ints.length ? "" : "peaksNone"),
  run: async (/** @type {Bag} */ c) => { const W = /** @type {any} */ (window); if (!W.MANINT) await loadScript("m:integrazioni-manuali.js"); const e = c.e; W.MANINT.copyList(e ? e.clientX : innerWidth / 2, e ? e.clientY : innerHeight / 2); } });
window.AREACOPY = { target, copy, put, say: notice };
