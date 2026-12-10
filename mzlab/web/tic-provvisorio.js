// @ts-check
// The provisional TIC of the first file of a loading, drawn at once in the chromatogram panel the file will open in: the MS1 rt/tic of the scan table (event mzlab-index
// with early_tic, idx-worker.js; tic-nativo.js for a .raw; the app sends it from its own index) arrives seconds before the index. Before the session the panel is a real
// chromatogram panel (addPanel: same axes, colours, zoom, data table) on the tab "pre", marked «Indexing», fed by this trace (grafici.js rawSeries reads p._pre).
// The first layout of its file takes it over (tabs.js defaultLayoutTab → adopt): the canvas and the zoom stay, the engine's TIC replaces the early one in place and the
// spectrum, XIC and map arrive with the index. A blank, MS2, MRM or infusion file opened first leaves it (settle, open-now.js). Lazy ES module, loaded by area-lavoro.js.
import { createXicProv } from "./xic-provvisorio.js";
const W = /** @type {any} */ (window);
const T = (/** @type {string} */ k, /** @type {any} */ p) => I18N.t(k, p);
/** @type {Map<string, { rt: number[], y: number[] }>} */ const tics = new Map();
/** @type {any} */ let pre = null;     // the panel while it waits for the index
let shownKey = "", lastPc = 0, busy = false;
// an XIC asked while the file is indexed: the field in the panel header and its panel (xic-provvisorio.js)
const XP = createXicProv({ pre: () => pre, name: () => shownKey });

// the file whose TIC is shown: the first row of the loading, in order of arrival, that is still loading and has its TIC (the session opens files in that order)
function pick() {
  const rows = CONVROWS.rows.filter((/** @type {ConvRow} */ r) => r.state !== "fail" && r.state !== "cancel" && tics.has(r.name))
    .sort((/** @type {ConvRow} */ a, /** @type {ConvRow} */ b) => CONVROWS.rank(a.name) - CONVROWS.rank(b.name));
  return rows[0] || null;
}
// the series as rawSeries gives it for the first file of a session (k 0, first colour of the palette)
function series() {
  const t = /** @type {{ rt: number[], y: number[] }} */ (tics.get(shownKey));
  if (typeof setPal === "function") setPal(UIP.pal);
  return { x: t.rt, y: t.y, color: PAL[0], dash: [], name: noExt(shownKey), k: 0, key: "c|0|tic", ion: "TIC", provvisorio: true };
}
function mark() {
  const n = pre && pre.el.querySelector(".pre-ix");
  if (n) n.textContent = T("load.tprov.ix", { pc: I18N.fix(lastPc, 0) });
  XP.sync();
}
// the tools of the panel and of the panel bar wait for the index (no spectrum, integration or export of a file the engine has not opened yet); zoom and pan work on the canvas
function lock(/** @type {boolean} */ on) {
  if (!pre) return;
  [...pre.el.querySelectorAll(".tbs, .ctl, .ttl"), document.getElementById("pbar")].forEach(e => { if (e) /** @type {HTMLElement} */ (e).inert = on; });      // #pbar: the panel bar (pbar.js) holds the same tools
  pre.el.classList.toggle("pre", on); pre.el.toggleAttribute("aria-busy", on);
}
function create() {
  const [hc] = W.ticSpecHeights();
  pre = addPanel("chrom", { tab: "pre", kind: "tic", x: 0, y: 0, w: hostWidth(), h: hc, full: true, _pre: series });
  const hd = pre.el.querySelector(".hd"), n = document.createElement("span");
  n.className = "pre-ix sm muted"; n.setAttribute("role", "status");
  hd.insertBefore(n, hd.querySelector(".ctl"));
  lock(true); mark(); XP.wire(pre);
  syncWork(); fitWidth();      // the panels take the place of the landing; the width is the real one from now on
}
/** the panel leaves: the loading was cancelled or failed, or its file did not open in it */
function drop() {
  const p = pre; XP.drop(); pre = null; shownKey = "";
  if (!p) return;
  if (E.panels.includes(p)) closePanel(p);
  syncWork();
}
function sync() {
  if (busy) return;
  busy = true;
  try {
    const loading = (typeof UPBUSY !== "undefined" && UPBUSY > 0) || OPENNOW.busy() > 0;
    if (!loading) tics.clear();
    if (S.sess) return;      // from here the first layout of the session takes the panel (adopt) or settle removes it
    const r = loading && !E.panels.some((/** @type {Pannello} */ q) => q.tab !== "pre") ? pick() : null;      // its own panels (the TIC, the XIC asked from it) are on the tab "pre"
    if (!r) { drop(); return; }
    lastPc = r.state === "done" ? 100 : Math.round(r.pc || 0);
    if (pre && shownKey === r.name) { mark(); return; }
    drop();
    shownKey = r.name; create();
  } finally { busy = false; }
}
/** the first layout of `f0` takes the panel: the same object, canvas and zoom, on the file's tab and the layout's size; null when it is not this file's */
function adopt(/** @type {string} */ t, /** @type {FileAperto} */ f0, /** @type {number} */ w, /** @type {number} */ h) {
  const p = pre;
  if (!p || !f0 || !E.panels.includes(p) || fileBase(f0.file) !== fileBase(shownKey)) return null;
  lock(false); p.el.querySelector(".pre-ix")?.remove(); p.el.querySelector(".pre-xic")?.remove(); XP.adopt(t);
  pre = null; shownKey = ""; delete p._pre;
  Object.assign(p, { tab: t, x: 0, y: 0, w, h, full: true });
  apply(p); ctl(p); draw(p);
  return p;
}
function onIndex(/** @type {any} */ d) {
  if (d && d.name && d.early_tic && d.early_tic.rt && d.early_tic.rt.length > 1) tics.set(d.name, { rt: d.early_tic.rt, y: d.early_tic.y || d.early_tic.tic });
  if (d && d.name && (d.early_tic || shownKey === d.name)) sync();
}
addEventListener("mzlab-index", (/** @type {any} */ e) => onIndex(e && e.detail));
// feed: the events that arrived before this module was loaded (area-lavoro.js loads it at the first early_tic)
W.TICPROV = { sync, adopt, drop, settle: () => { if (pre) drop(); }, panel: () => pre, panels: () => [pre, XP.panel()].filter(Boolean), feed: (/** @type {any[]} */ ds) => ds.forEach(onIndex) };
