// @ts-strict
// @ts-noany
// The rows of the feature table of the page, drawn on the RT x m/z map (module, loaded the first time the "features" switch is on and a table is open).
// The table publishes `window.mzfeat` ({ names, rows, total, pick, sel }) each time its rows change; this module only draws them and links both ways:
// a click on a marker selects the row in the table and opens «How it is extracted» on its window; a row picked in the table centres the map on it.
// A marker is a hollow ring, solid when the cell is detected and dashed when it is filled in: shape and stroke, never colour alone. Nothing is computed here.
/** @typedef {{ id: number, mz: number, rt: number, lo: number | null, hi: number | null, states: string[] }} FeatRow */
/** @typedef {{ names: string[], rows: FeatRow[], total?: number, pick?: (id: number) => void, sel?: number | null }} FeatReg */
/** @param {string} k @param {Record<string, any>} [o] */
const T = (k, o) => I18N.t(k, o);
export const MAX_DRAWN = 1500;                           // markers drawn at once; the rest are counted, never silently dropped
const norm = (/** @type {any} */ s) => String(s || "").replace(/\.(mzml|mzxml|wiff2?|raw|d|dam|cdf)$/i, "").toLowerCase();
const reg = () => /** @type {FeatReg | null} */ (/** @type {any} */ (window).mzfeat || null);

/** the column of the table that is the file shown on the map, or -1 */
export function colOf(/** @type {PannelloMappa} */ p) {
  const r = reg(), f = p._a && p._a.f; if (!r || !f) return -1;
  const mine = [norm(f.file), norm(f.label)];
  return r.names.findIndex(n => mine.includes(norm(n)));
}
const present = (/** @type {string} */ s) => s === "detected" || s === "filled" || s === "targeted";

/** the rows of the table that are present in the shown file and inside the view: { rows (up to MAX_DRAWN), inView, all } */
export function visible(/** @type {PannelloMappa} */ p) {
  const r = reg(), c = colOf(p), a = p._a; if (!r || c < 0 || !a) return { rows: [], inView: 0, all: 0 };
  const there = r.rows.filter(q => present(q.states[c]));
  const inView = there.filter(q => q.rt >= a.x0 && q.rt <= a.x1 && q.mz >= a.y0 && q.mz <= a.y1);
  return { rows: inView.slice(0, MAX_DRAWN), inView: inView.length, all: there.length };
}

export function draw(/** @type {PannelloMappa} */ p, /** @type {CanvasRenderingContext2D} */ g) {
  const s = MAPPA.st(p), a = p._a, r = reg(); s.fm = [];
  if (!r || !a) return;
  const c = colOf(p), v = visible(p), ink = getComputedStyle(document.documentElement).getPropertyValue("--ink") || "#000", halo = getComputedStyle(document.documentElement).getPropertyValue("--panel") || "#fff", acc = getComputedStyle(document.documentElement).getPropertyValue("--accent") || ink;
  g.save();
  for (const q of v.rows) {
    const x = a.X(q.rt), y = a.Y(q.mz), on = r.sel === q.id, filled = q.states[c] === "filled";
    s.fm.push({ id: q.id, x, y });
    g.beginPath(); g.arc(x, y, on ? 6 : 4.5, 0, 2 * Math.PI);
    g.lineWidth = on ? 5 : 3.4; g.strokeStyle = halo; g.setLineDash([]); g.globalAlpha = .9; g.stroke();   // halo of the panel colour: readable on viridis and on the difference map
    g.globalAlpha = 1; g.lineWidth = on ? 2.4 : 1.5; g.strokeStyle = on ? acc : ink; g.setLineDash(filled ? [2, 2] : []); g.stroke();
    if (on) { g.setLineDash([]); g.beginPath(); g.moveTo(x - 10, y); g.lineTo(x - 7, y); g.moveTo(x + 7, y); g.lineTo(x + 10, y); g.moveTo(x, y - 10); g.lineTo(x, y - 7); g.moveTo(x, y + 7); g.lineTo(x, y + 10); g.stroke(); }
  }
  g.setLineDash([]); g.fillStyle = ink; g.font = "11px sans-serif"; g.textAlign = "left";
  const hidden = v.inView - v.rows.length;
  g.fillText(hidden > 0 ? T("mapfeat.count.cap", { n: v.rows.length, hidden, all: v.all }) : T("mapfeat.count", { n: v.rows.length, all: v.all }), 74, 14);
  g.restore();
}

/** the marker under (px, py), within 8 px, or null */
export function hit(/** @type {PannelloMappa} */ p, /** @type {number} */ px, /** @type {number} */ py) {
  const l = /** @type {{ id: number, x: number, y: number }[]} */ (MAPPA.st(p).fm || []); let best = null, bd = 64;
  for (const q of l) { const d = (q.x - px) ** 2 + (q.y - py) ** 2; if (d <= bd) { bd = d; best = q; } }
  return best;
}

/** a click on a marker: the row is selected in the table and the box «How it is extracted» opens on its window; true when it took the click */
export function click(/** @type {PannelloMappa} */ p, /** @type {number} */ px, /** @type {number} */ py) {
  const q = hit(p, px, py), r = reg(); if (!q || !r) return false;
  r.sel = q.id; if (r.pick) r.pick(q.id);
  show(p, q.id, false); return true;
}

/** the map is centred on the row (the zoom keeps its size) and the box «How it is extracted» is put on its window */
export async function show(/** @type {PannelloMappa} */ p, /** @type {number} */ id, /** @type {boolean} */ centre) {
  const r = reg(), a = p._a; if (!r || !a || colOf(p) < 0) return;
  const row = r.rows.find(q => q.id === id); if (!row) return;
  r.sel = id;
  if (centre) {
    const w = a.x1 - a.x0, h = a.y1 - a.y0, lo = Math.min(Math.max(row.rt - w / 2, a.full[0]), Math.max(a.full[0], a.full[1] - w)), ylo = Math.min(Math.max(row.mz - h / 2, a.fullY[0]), Math.max(a.fullY[0], a.fullY[1] - h));
    pushZh(p);                                           // the move is one step of the zoom history
    if (p.zoom || w < a.full[1] - a.full[0] - 1e-9) p.zoom = [lo, lo + w];
    if (p.zoomY || h < a.fullY[1] - a.fullY[0] - 1e-9) p.zoomY = [ylo, ylo + h];
    await draw2(p);
  }
  if (!window.MAPEX) { try { window.MAPEX = await import("./mappa-estrai.js"); } catch (e) { console.error(e); return; } }
  MAPEX.place(p, row); MAPPA.redraw(p);
}
const draw2 = async (/** @type {PannelloMappa} */ p) => { if (typeof window.draw === "function") await window.draw(p); else MAPPA.redraw(p); };

const maps = () => /** @type {PannelloMappa[]} */ (E.panels.filter((/** @type {PannelloMappa} */ p) => p.type === "map" && p._a && p._a.map));
/** the table picked a row: every 2D map that shows a file of the table centres on it (the table calls it, with `PREF.feat` on) */
export function follow(/** @type {number} */ id) { if (MAPPA.prefs.feat) maps().filter(p => colOf(p) >= 0).forEach(p => show(p, id, true)); }
/** the rows of the table changed, or the switch was turned: the maps are drawn again (the module is in `window.MAPFEAT` once the table has loaded it) */
export function changed() { maps().forEach(p => MAPPA.redraw(p)); }
/** the switch of the map bar: loads the module, then says that no table is open when none is */
export function toggled(/** @type {boolean} */ on) { if (on && !/** @type {any} */ (window).mzfeat) nearMsg(T("mapfeat.none")); changed(); }
window.MAPFEAT = { draw, hit, click, show, visible, colOf, follow, changed, toggled };       // what mappa.js and the table call
