// @ts-strict
// @ts-noany
// The rows of the feature table of the page as markers on the RT x m/z map (module, loaded the first time the switch «features» is turned on).
// One marker per row that is detected or gap-filled in the file shown; only the rows inside the view are drawn, up to a cap, and the map says how many are hidden.
// The table is read through window.FEATMAP (published by TP_Mine/js/37_feature_table.js); nothing is computed here: rows, states and RT edges come from the engine.
/**
 * @typedef {{ id: number, mz: number, rt: number, lo: number | null, hi: number | null, states: string[] }} FeatRow
 * @typedef {{ names: string[], rows: () => FeatRow[], open: (id: number) => boolean, openId: () => number | null, alive: () => boolean }} FeatBridge
 * @typedef {{ row: FeatRow, x: number, y: number, filled: boolean }} FeatDot
 */
/** @param {string} k @param {Record<string, any>} [o] */
const T = (k, o) => I18N.t(k, o);
const CAP = 1500;                                       // markers drawn at most (the rest is counted, never silently dropped)
const HIT = 9;                                          // px around a marker that count as a click on it
/** @type {Set<any>} */ const panels = new Set();
const base = (/** @type {string} */ s) => String(s || "").replace(/\.(mzml|mzidx|raw|d|wiff2?)$/i, "").toLowerCase();
const bridge = () => /** @type {FeatBridge | null} */ ((/** @type {any} */ (window)).FEATMAP && FEATMAP.alive() ? FEATMAP : null);

/** the column of the table that is the file of the map, or -1 */
function column(/** @type {FeatBridge} */ b, /** @type {any} */ p) {
  const f = p._a && p._a.f; if (!f) return -1;
  const want = base(f.label || f.name); return b.names.findIndex(n => base(n) === want);
}
/** the rows present in the file and inside the view, with their pixels; cached until the view, the file or the table change */
function visible(/** @type {any} */ p) {
  const b = bridge(), a = p._a, s = MAPPA.st(p); if (!b || !a) return null;
  const j = column(b, p), rows = b.rows(), key = [j, a.x0, a.x1, a.y0, a.y1, a.W, a.H].join("|");
  if (s.fmc && s.fmc.key === key && s.fmc.rows === rows) return s.fmc;
  /** @type {FeatDot[]} */ const dots = []; let hidden = 0;
  if (j >= 0) for (const r of rows) {
    const st = r.states[j]; if (st !== "detected" && st !== "filled") continue;
    if (r.rt < a.x0 || r.rt > a.x1 || r.mz < a.y0 || r.mz > a.y1) continue;
    if (dots.length >= CAP) { hidden++; continue; }
    dots.push({ row: r, x: a.X(r.rt), y: a.Y(r.mz), filled: st === "filled" });
  }
  return (s.fmc = { key, rows, dots, hidden, j });
}
/** diamond = detected, dashed diamond = gap-filled: shape and line, never colour alone; a light halo under a dark line keeps it readable on viridis and on the difference map */
function mark(/** @type {CanvasRenderingContext2D} */ g, /** @type {number} */ x, /** @type {number} */ y, /** @type {boolean} */ filled, /** @type {boolean} */ on) {
  const r = on ? 6.5 : 4.5; g.beginPath(); g.moveTo(x, y - r); g.lineTo(x + r, y); g.lineTo(x, y + r); g.lineTo(x - r, y); g.closePath();
  g.setLineDash([]); g.lineWidth = on ? 4.4 : 3.2; g.strokeStyle = css("--panel"); g.stroke();
  g.setLineDash(filled ? [2.5, 2] : []); g.lineWidth = on ? 2.4 : 1.4; g.strokeStyle = on ? css("--accent") : css("--ink"); g.stroke(); g.setLineDash([]);
}
export function overlay(/** @type {any} */ p, /** @type {CanvasRenderingContext2D} */ g) {
  panels.add(p); const v = visible(p), s = MAPPA.st(p); if (!v) { s.fmn = ""; return; }
  const sel = bridge()?.openId();
  g.save(); for (const d of v.dots) mark(g, d.x, d.y, d.filled, d.row.id === sel); g.restore();
  const txt = v.j < 0 ? T("mappa.feat.nofile") : v.hidden ? T("mappa.feat.cap", { n: v.dots.length, h: v.hidden }) : T("mappa.feat.n", { n: v.dots.length });
  g.save(); g.font = fpx(11); g.textAlign = "left"; g.fillStyle = css("--ink"); g.strokeStyle = css("--panel"); g.lineWidth = 3;
  const x = p._a.W - 8 - g.measureText(txt).width, y = 14; g.textAlign = "left"; g.strokeText(txt, x, y); g.fillText(txt, x, y); g.restore();
  s.fmn = txt;
}
/** the marker under (px, py), or null */
export function hit(/** @type {any} */ p, /** @type {number} */ px, /** @type {number} */ py) {
  const v = visible(p); if (!v) return null; let best = null, bd = HIT * HIT + 1;
  for (const d of v.dots) { const q = (d.x - px) ** 2 + (d.y - py) ** 2; if (q < bd) { bd = q; best = d.row; } }
  return best;
}
/** a click on a marker: the row is chosen in the table and «How it is extracted» opens on it */
export async function click(/** @type {any} */ p, /** @type {number} */ px, /** @type {number} */ py) {
  const r = hit(p, px, py), b = bridge(); if (!r || !b) return false;
  b.open(r.id); await explainRow(p, r); return true;
}
async function explainRow(/** @type {any} */ p, /** @type {FeatRow} */ r) {
  if (!window.MAPEX) { try { window.MAPEX = await import("./mappa-estrai.js"); } catch (e) { console.error(e); nearMsg(T("mapex.err")); return; } }
  MAPEX.startAt(p, { rt: r.rt, mz: r.mz, w: r.lo != null && r.hi != null ? r.hi - r.lo : 0 });
}
/** a row chosen in the table: every map with markers on centres on it */
function chosen(/** @type {number} */ id) {
  const b = bridge(), r = b && b.rows().find(x => x.id === id); if (!r) return;
  for (const p of panels) { if (!p.el || !p.el.isConnected) { panels.delete(p); continue; } if (MAPPA.prefs.feat && p._a && p._a.map) MAPPA.follow(p, r, true); }
}
/** the table changed (new rows, new filters): the markers are drawn again */
function changed() { for (const p of panels) { if (!p.el || !p.el.isConnected) { panels.delete(p); continue; } MAPPA.st(p).fmc = null; MAPPA.redraw(p); } }
addEventListener("featmap", changed);
addEventListener("featmap:open", (/** @type {any} */ e) => chosen(e.detail));
