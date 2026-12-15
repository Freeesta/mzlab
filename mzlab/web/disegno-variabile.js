// @ts-check
// Variable bond of the Drawing (button of the left bar, disegno-barra.js): a substituent on «any free position» of one ring, as ChemDraw's variable attachment.
// A click inside a ring adds a C joined by a real bond to one ring atom that still has an H (so formula and masses are right: an OH takes the place of an H,
// +O), plus the multicentre data S-group «MZLAB_ENDPTS» on the ring atoms with an H and the new atom (disegno-parziali.js). parentesi.js draws the bond from
// the substituent to the ring centre and the real bond stays hidden. Dragging the substituent with the tool on turns it around the ring (it snaps to the
// middle of a ring bond); ←/→ do the same from the keyboard. Groups and atoms are then attached to the new C with Ketcher's own tools.
import { ketIndex, multis, KEY_M, ANY, KEEP_VIEW } from "./disegno-parziali.js";
import { atomAt } from "./disegno-radicale.js";

/** @typedef {{ x: number, y: number }} Pt */

/** Ketcher's implicit H of atom `id` (0 when not computed) */
export const hOf = (/** @type {any} */ st, /** @type {number} */ id) => { const a = st.atoms.get(id); return a ? Math.max(0, +(a.implicitH ?? 0) || 0) : 0; };

/** the neighbours of every atom */
function adjacency(/** @type {any} */ st) {
  /** @type {Map<number, number[]>} */ const nb = new Map();
  st.atoms.forEach((/** @type {any} */ _a, /** @type {number} */ id) => nb.set(id, []));
  st.bonds.forEach((/** @type {any} */ b) => { nb.get(b.begin)?.push(b.end); nb.get(b.end)?.push(b.begin); });
  return nb;
}

/**
 * The rings of the drawing: for every bond, the shortest cycle through it (the smallest rings of a fused system, each once), atoms in drawing order.
 * @returns {number[][]}
 */
export function rings(/** @type {any} */ st) {
  const nb = adjacency(st), seen = new Set(), out = /** @type {number[][]} */ ([]);
  st.bonds.forEach((/** @type {any} */ b) => {
    // shortest path begin → end without the bond itself
    const prev = new Map([[b.begin, -1]]), todo = [b.begin];
    while (todo.length && !prev.has(b.end)) {
      const u = /** @type {number} */ (todo.shift());
      for (const v of nb.get(u) || []) if (!prev.has(v) && !(u === b.begin && v === b.end)) { prev.set(v, u); todo.push(v); }
    }
    if (!prev.has(b.end)) return;
    const cyc = []; for (let v = b.end; v !== -1; v = /** @type {number} */ (prev.get(v))) cyc.push(v);
    if (cyc.length < 3 || cyc.length > 12) return;
    const key = [...cyc].sort((x, y) => x - y).join(",");
    if (!seen.has(key)) { seen.add(key); out.push(cyc); }
  });
  return out;
}

const centre = (/** @type {Pt[]} */ ps) => ({ x: ps.reduce((s, p) => s + p.x, 0) / ps.length, y: ps.reduce((s, p) => s + p.y, 0) / ps.length });
function inside(/** @type {Pt[]} */ poly, /** @type {Pt} */ p) {
  let c = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const a = poly[i], b = poly[j];
    if ((a.y > p.y) !== (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x) c = !c;
  }
  return c;
}

/** the ring at the point `p`: the smallest ring around it, else the smallest ring of the atom under it; null when there is none */
export function ringAt(/** @type {any} */ st, /** @type {Pt} */ p) {
  const rs = rings(st), pts = (/** @type {number[]} */ r) => r.map(i => st.atoms.get(i).pp);
  const around = rs.filter(r => inside(pts(r), p)).sort((a, b) => a.length - b.length);
  if (around.length) return around[0];
  const id = atomAt(st, p);
  return id == null ? null : rs.filter(r => r.includes(id)).sort((a, b) => a.length - b.length)[0] || null;
}

/** the ring of a variable bond: the smallest ring with its anchor atom that holds most of its candidates */
export function ringOf(/** @type {any} */ st, /** @type {{ ends: number[], anchor: number }} */ m) {
  const rs = rings(st).filter(r => r.includes(m.anchor));
  return rs.sort((a, b) => m.ends.filter(i => b.includes(i)).length - m.ends.filter(i => a.includes(i)).length || a.length - b.length)[0] || null;
}

/** the anchor (ring atom bonded to the substituent) of a multicentre */
export const anchorOf = (/** @type {any} */ st, /** @type {{ sub: number, bond: number }} */ m) => { const b = st.bonds.get(m.bond); return b.begin === m.sub ? b.end : b.begin; };
/** H a candidate needs for the variable bond: its order (=O takes two H from one atom, so only a CH2 can carry a ketone) */
export const needOf = (/** @type {any} */ st, /** @type {{ bond: number }} */ m) => { const t = st.bonds.get(m.bond)?.type; return t === 2 || t === 3 ? t : 1; };

/**
 * Where the substituent of a ring goes for the direction `want` (from the ring centre): out of the middle of the ring bond closest to that direction, one
 * bond length beyond it (0.7). `k` instead picks the k-th ring bond. Returns the point and the index of the ring bond.
 */
export function slot(/** @type {any} */ st, /** @type {number[]} */ ring, /** @type {Pt | null} */ want, /** @type {number} */ k = -1) {
  const ps = ring.map(i => st.atoms.get(i).pp), c = centre(ps), n = ps.length;
  const mids = ps.map((p, i) => ({ x: (p.x + ps[(i + 1) % n].x) / 2, y: (p.y + ps[(i + 1) % n].y) / 2 }));
  let best = k >= 0 ? ((k % n) + n) % n : 0;
  if (k < 0) {
    const ang = (/** @type {Pt} */ q) => Math.atan2(q.y - c.y, q.x - c.x);
    const far = (/** @type {Pt} */ q) => { let d = Infinity; st.atoms.forEach((/** @type {any} */ a) => { d = Math.min(d, Math.hypot(a.pp.x - q.x, a.pp.y - q.y)); }); return d; };
    const out = (/** @type {number} */ i) => { const m = mids[i], l = Math.hypot(m.x - c.x, m.y - c.y) || 1; return { x: c.x + (m.x - c.x) / l * (l + 0.7), y: c.y + (m.y - c.y) / l * (l + 0.7) }; };
    if (want && Math.hypot(want.x - c.x, want.y - c.y) > 0.15) {
      // the side nearest the click, skipping a side whose place is taken (another group already sits there): never two groups on one spot
      const a = ang(want), diff = (/** @type {number} */ x) => Math.abs(Math.atan2(Math.sin(x - a), Math.cos(x - a)));
      const order = mids.map((_m, i) => i).sort((i, j) => diff(ang(mids[i])) - diff(ang(mids[j])));
      best = order.find(i => far(out(i)) > 0.5) ?? order[0];
    } else {                                                                         // a click on the centre: the freest side
      best = mids.reduce((bi, _m, i) => far(out(i)) > far(out(bi)) + 1e-6 ? i : bi, 0);
    }
  }
  const m = mids[best], l = Math.hypot(m.x - c.x, m.y - c.y) || 1;
  return { at: { x: c.x + (m.x - c.x) / l * (l + 0.7), y: c.y + (m.y - c.y) / l * (l + 0.7) }, edge: best, c };
}

/** the candidate with `need` H nearest to `p` (`keep` counts as having them: it is the anchor now) */
function nearestFree(/** @type {any} */ st, /** @type {number[]} */ ids, /** @type {Pt} */ p, /** @type {number} */ keep = -1, need = 1) {
  let best = -1, d = Infinity;
  for (const i of ids) { if (i !== keep && hOf(st, i) < need) continue; const a = st.atoms.get(i).pp, e = Math.hypot(a.x - p.x, a.y - p.y); if (e < d) { d = e; best = i; } }
  return best;
}

/**
 * Adds a variable bond on `ring` toward the point `want`: a C at the slot, bonded to the nearest ring atom with an H, and the S-group on the ring atoms with an
 * H. "noH" when no ring atom has an H left, "fail" when the .ket could not be written.
 * @returns {Promise<"ok" | "noH" | "fail">}
 */
export async function addVariable(/** @type {any} */ K, /** @type {number[]} */ ring, /** @type {Pt | null} */ want) {
  const st = K.editor.struct(), withH = ring.filter(i => hOf(st, i) > 0);
  if (!withH.length) return "noH";
  const held = new Set(multis(K).map(m => anchorOf(st, m))), free = ring.filter(i => hOf(st, i) > 0 || held.has(i));   // another variable bond's atom stays a candidate
  const s = slot(st, ring, want), anchor = nearestFree(st, withH, s.at);
  const j = JSON.parse(await K.getKet()), at = ketIndex(j, st, ring);
  if (!at || new Set(at.map(a => a.mol)).size !== 1) return "fail";
  const mol = j[at[0].mol], idx = new Map(ring.map((id, n) => [id, at[n].idx])), n = mol.atoms.length;
  mol.atoms.push({ label: "C", location: [s.at.x, -s.at.y, 0] });
  (mol.bonds = mol.bonds || []).push({ type: 1, atoms: [idx.get(anchor), n] });
  (mol.sgroups = mol.sgroups || []).push({ type: "DAT", atoms: [...free.map(i => /** @type {number} */ (idx.get(i))), n], context: "Fragment", fieldName: KEY_M, fieldData: ANY });
  delete mol.atoms[/** @type {number} */ (idx.get(anchor))].implicitHCount;             // Ketcher counts the H again
  await K.setMolecule(JSON.stringify(j), KEEP_VIEW);
  return "ok";
}

/** the atoms of the substituent: from its first atom, never back through the anchor */
export function subtree(/** @type {any} */ st, /** @type {number} */ sub, /** @type {number} */ anchor) {
  const nb = adjacency(st), seen = new Set([sub]), todo = [sub];
  while (todo.length) for (const v of nb.get(/** @type {number} */ (todo.pop())) || []) if (v !== anchor && !seen.has(v)) { seen.add(v); todo.push(v); }
  return seen.has(anchor) ? null : [...seen];                                         // a substituent closing back on the ring is not one that can turn
}

/**
 * Turns the variable bond `m` to the ring bond `edge` (index in ringOf order): the substituent and everything on it rotate about the ring centre, and the real
 * bond moves to the nearest candidate with an H. One undo step. False when nothing changed or the drawing could not be written.
 */
export async function moveVariable(/** @type {any} */ K, /** @type {{ sub: number, ends: number[], bond: number, atoms: number[] }} */ m, /** @type {number} */ edge) {
  const st = K.editor.struct(), anchor = anchorOf(st, m), ring = ringOf(st, { ends: m.ends, anchor }), part = ring && subtree(st, m.sub, anchor);
  if (!ring || !part) return false;
  const s = slot(st, ring, null, edge), p0 = st.atoms.get(m.sub).pp;
  const a0 = Math.atan2(p0.y - s.c.y, p0.x - s.c.x), a1 = Math.atan2(s.at.y - s.c.y, s.at.x - s.c.x), cos = Math.cos(a1 - a0), sin = Math.sin(a1 - a0);
  if (Math.abs(a1 - a0) < 1e-3) return false;
  const rot = (/** @type {Pt} */ p) => ({ x: s.c.x + (p.x - s.c.x) * cos - (p.y - s.c.y) * sin, y: s.c.y + (p.x - s.c.x) * sin + (p.y - s.c.y) * cos });
  const to = nearestFree(st, m.ends, s.at, anchor, needOf(st, m));
  const ids = [...new Set([...part, ...m.ends, anchor, to])], j = JSON.parse(await K.getKet()), at = ketIndex(j, st, ids);
  if (!at || new Set(at.map(a => a.mol)).size !== 1 || to < 0) return false;
  const mol = j[at[0].mol], idx = new Map(ids.map((id, n) => [id, at[n].idx]));
  for (const id of part) { const q = rot(st.atoms.get(id).pp), a = mol.atoms[/** @type {number} */ (idx.get(id))]; a.location = [q.x, -q.y, a.location ? a.location[2] || 0 : 0]; }
  if (to !== anchor) {
    const ia = idx.get(anchor), is = idx.get(m.sub), it = idx.get(to);
    const bd = (mol.bonds || []).find((/** @type {any} */ b) => (b.atoms[0] === ia && b.atoms[1] === is) || (b.atoms[0] === is && b.atoms[1] === ia));
    if (bd) bd.atoms = bd.atoms[0] === is ? [is, it] : [it, is];
    for (const i of [ia, it]) delete mol.atoms[/** @type {number} */ (i)].implicitHCount;   // Ketcher counts the H again
  }
  await K.setMolecule(JSON.stringify(j), KEEP_VIEW);
  return true;
}

/**
 * How a variable bond is drawn and written: its anchor, its ring, the candidates that can still take it (an H left, or the anchor), the ring centre, and
 * `full` when the candidates are every free position of the ring (then no circles: «any position» is what the bond into the ring says).
 */
export function look(/** @type {any} */ st, /** @type {{ sub: number, ends: number[], bond: number }} */ m, /** @type {{ sub: number, bond: number }[]} */ all = [m]) {
  const anchor = anchorOf(st, m), ring = ringOf(st, { ends: m.ends, anchor }), need = needOf(st, m);
  const held = new Map(all.map(q => [anchorOf(st, q), needOf(st, q)]));          // atom -> H its group took
  // a position taken by a variable bond is still free when it had the H this one needs (the other group may sit there instead): =O needs two on one atom
  const free = (/** @type {number} */ i) => st.atoms.has(i) && (i === anchor || hOf(st, i) + (held.get(i) || 0) >= need), ends = m.ends.filter(free);
  const c = centre((ring || ends).map(i => st.atoms.get(i).pp)), ps = (ring || []).map(i => st.atoms.get(i).pp);
  // as ChemDraw draws it: from the group across the middle of the nearest ring bond, and on toward the ring centre, stopping 0.45 of the way from that bond to
  // the centre (clear of the ring atoms; two groups on one ring never meet, even on opposite sides)
  const s = st.atoms.get(m.sub).pp;
  const edge = ps.reduce((b, p, i) => { const q = ps[(i + 1) % ps.length], mid = { x: (p.x + q.x) / 2, y: (p.y + q.y) / 2 }, d = Math.hypot(mid.x - s.x, mid.y - s.y);
    return d < b.d ? { d, mid } : b; }, { d: Infinity, mid: c });
  return { anchor, ring, ends, c, end: { x: edge.mid.x + (c.x - edge.mid.x) * 0.45, y: edge.mid.y + (c.y - edge.mid.y) * 0.45 }, full: !!ring && ring.filter(i => held.has(i) || hOf(st, i) > 0).every(i => ends.includes(i)) };
}

/**
 * After the variable bond was made double (a ketone): an anchor that cannot carry it (aromatic, or a valence Ketcher flags) hands the bond to the nearest
 * candidate with two H; with none (an aromatic ring takes no =O) the bond goes back to single and the answer is "noH". "ok" when moved, null when nothing to do.
 * Each place is fitted once: an undo of the fit is left as the user wants it.
 * @returns {Promise<"ok" | "noH" | null>}
 */
export async function fitOrders(/** @type {any} */ K) {
  const st = K.editor.struct();
  for (const m of multis(K)) {
    const anchor = anchorOf(st, m), need = needOf(st, m), a = st.atoms.get(anchor);
    let arom = false; st.bonds.forEach((/** @type {any} */ b) => { if (b.type === 4 && (b.begin === anchor || b.end === anchor)) arom = true; });
    if (need < 2 || !a || !(a.badConn || arom)) continue;                              // Ketcher does not flag an aromatic C with an extra double bond
    const sp = st.atoms.get(m.sub).pp, key = [a.pp.x, a.pp.y, sp.x, sp.y].map(v => v.toFixed(2)).join();
    if (fitted.has(key)) continue;                                                     // fixed once and undone by the user: their choice stands
    fitted.add(key);
    const to = nearestFree(st, m.ends.filter(i => i !== anchor), a.pp, -1, need);
    const j = JSON.parse(await K.getKet()), at = ketIndex(j, st, [anchor, m.sub, to < 0 ? anchor : to]);
    if (!at || new Set(at.map(x => x.mol)).size !== 1) return null;
    const mol = j[at[0].mol], [ia, is, it] = at.map(x => x.idx);
    const bd = (mol.bonds || []).find((/** @type {any} */ b) => b.atoms.includes(ia) && b.atoms.includes(is));
    if (!bd) return null;
    if (to < 0) bd.type = 1;                                                           // no atom with two H (an aromatic ring): back to a single bond
    else bd.atoms = bd.atoms[0] === is ? [is, it] : [it, is];
    for (const i of [ia, it]) delete mol.atoms[i].implicitHCount;                       // Ketcher counts the H again
    await K.setMolecule(JSON.stringify(j), KEEP_VIEW);
    return to < 0 ? "noH" : "ok";
  }
  return null;
}
/** anchor and substituent places of the double bonds already fitted once (an undo brings the same places back) */
const fitted = new Set();

/** the variable bonds of the atoms `ids` (all of them without `ids`) */
export function variablesOf(/** @type {any} */ K, /** @type {Iterable<number> | null} */ ids = null) {
  const all = multis(K); if (!ids) return all;
  const set = new Set(ids); return all.filter(m => set.has(m.sub));
}

/** Preselect the substituent before Ketcher's Select tool runs. Otherwise it expands the atom to every member
 * of its data S-group, including the ring. A selected real anchor bond would bring its ring atom into a copy. */
function selectGroup(/** @type {any} */ K, /** @type {{ sub: number, bond: number }} */ m) {
  const st = K.editor.struct(), atoms = subtree(st, m.sub, anchorOf(st, m));
  if (!atoms) return;
  const ids = new Set(atoms), bonds = /** @type {number[]} */ ([]);
  st.bonds.forEach((/** @type {any} */ b, /** @type {number} */ id) => { if (ids.has(b.begin) && ids.has(b.end)) bonds.push(id); });
  K.editor.selection(null);                  // clear any bond plates from an earlier selection
  K.editor.selection({ atoms, bonds });
}

/** touch.js also sends mousedown for a tap or drag, after excluding long presses and two-finger gestures. */
function mountGroupSelection(/** @type {Document} */ d, /** @type {() => any} */ getK, /** @type {() => void} */ changed) {
  d.addEventListener("mousedown", e => {
    if (e.button || e.shiftKey || e.ctrlKey || e.metaKey || e.altKey || d.documentElement.matches(".tp-var,.tp-rad")) return;
    const target = /** @type {Element | null} */ (e.target);
    if (!target?.closest?.('[class*="StructEditor-module_canvas"]')) return;
    const K = getK(), st = K.editor.struct();
    if (!st.sgroups.size || !K.editor.tool()?.isSelectionRunning) return;
    const hit = K.editor.findItem(e, ["atoms"]);
    if (!hit) return;
    const m = multis(K).find(v => subtree(st, v.sub, anchorOf(st, v))?.includes(hit.id));
    if (m) selectGroup(K, m);
  }, true);
  getK().editor.subscribe("selectionChange", () => { if (d.querySelector("#mz-parziali .mz-multicentro")) changed(); });
}

/** @type {((e: KeyboardEvent) => void) | null} */ let docEsc = null;

/**
 * The tool in Ketcher's document `d`. A click inside a ring adds a variable bond; a drag that starts on a substituent of a variable bond turns it around the
 * ring; ←/→ turn the last one touched. `note` shows a short message, `changed` runs after every change (labels, bar state), `others` turns the other mzLab
 * tools off.
 * @param {{ d: Document, K: () => any, changed: () => void, note: (key: string) => void, others: () => void }} o
 */
export function mountVariable(o) {
  let on = false, last = -1;                                                       // last = substituent atom of the variable bond last touched
  /** @type {{ m: any, ring: number[], c: Pt, id: number, x: number, y: number, moved: boolean, ghost: Pt | null } | null} */ let drag = null;
  const set = (/** @type {boolean} */ v) => { if (v && !on) o.others(); on = v; o.d.documentElement.classList.toggle("tp-var", v); if (!v) drag = null; o.changed(); };
  const el = (/** @type {any} */ t) => /** @type {Element | null} */ (t && typeof t.closest === "function" ? t : null);
  const other = (/** @type {EventTarget | null} */ t) => { const e = el(t); if (!e) return false; const mi = e.closest("#tp-bar [role=menuitem]"); return mi ? !mi.hasAttribute("data-tp-own") : !!e.closest('[class*="Toolbar-module"] button,[data-testid$="-toolbar"] button') && !e.closest("#tp-bar"); };
  const obj = (/** @type {{ clientX: number, clientY: number }} */ e) => o.K().editor.render.page2obj({ clientX: e.clientX, clientY: e.clientY });
  const done = (/** @type {Promise<any>} */ p) => { p.then(() => o.changed(), () => o.changed()); };
  /** the variable bond whose substituent (or a group on it) is at the point */
  const variableAt = (/** @type {Pt} */ p) => {
    const K = o.K(), st = K.editor.struct(), id = atomAt(st, p); if (id == null) return null;
    for (const m of multis(K)) { const part = subtree(st, m.sub, anchorOf(st, m)); if (part && part.includes(id)) return m; }
    return null;
  };
  mountGroupSelection(o.d, o.K, o.changed);
  let swallow = false;
  o.d.addEventListener("pointerdown", e => {
    swallow = false;
    if (!on || e.button !== 0 || el(e.target)?.closest('#tp-bar,[class*="Toolbar-module"],[role=dialog],[class*="App-module_top"]')) return;
    if (!el(e.target)?.closest('[class*="StructEditor-module_canvas"], svg')) return;
    e.preventDefault(); e.stopImmediatePropagation(); swallow = true;
    const K = o.K(), st = K.editor.struct(), p = obj(e), m = variableAt(p);
    if (m) {                                                                         // start turning this one
      const anchor = anchorOf(st, m), ring = ringOf(st, { ends: m.ends, anchor });
      if (ring) { last = m.sub; drag = { m, ring, c: centre(ring.map(i => st.atoms.get(i).pp)), id: e.pointerId, x: e.clientX, y: e.clientY, moved: false, ghost: null }; }
      return;
    }
    const ring = ringAt(st, p);
    if (!ring) { o.note("draw.var.noRing"); return; }
    done(addVariable(K, ring, p).then(r => { if (r === "noH") o.note("draw.var.full"); else if (r === "fail") o.note("draw.part.onePiece"); else { const ms = multis(o.K()); if (ms.length) last = ms[ms.length - 1].sub; } }));
  }, true);
  o.d.addEventListener("pointermove", e => {
    if (!drag || e.pointerId !== drag.id) return;
    if (!drag.moved && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 4) return;   // a click is not a drag
    drag.moved = true; e.preventDefault(); e.stopImmediatePropagation();
    drag.ghost = slot(o.K().editor.struct(), drag.ring, obj(e)).at; o.changed();
  }, true);
  const end = (/** @type {PointerEvent} */ e) => {
    if (!drag || e.pointerId !== drag.id) return;
    const g = drag; drag = null;
    if (e.type === "pointercancel") { o.changed(); return; }
    if (!g.moved) { selectGroup(o.K(), g.m); return; }
    const k = slot(o.K().editor.struct(), g.ring, obj(e)).edge;
    done(moveVariable(o.K(), g.m, k));                                              // ringOf gives the same ring, so the edge index carries over
  };
  o.d.addEventListener("pointerup", end, true); o.d.addEventListener("pointercancel", end, true);
  for (const k of ["pointerup", "mousedown", "mouseup", "click"]) o.d.addEventListener(k, e => { if (swallow) { e.stopImmediatePropagation(); e.preventDefault(); if (k === "click") swallow = false; } }, true);
  o.d.addEventListener("click", e => { if (on && other(e.target)) set(false); }, true);
  o.d.addEventListener("keydown", e => {
    if (!on) return;
    if (e.key === "Escape") { set(false); return; }
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    const K = o.K(), st = K.editor.struct(), ms = multis(K), m = ms.find(q => q.sub === last) || ms[ms.length - 1]; if (!m) return;
    e.preventDefault(); e.stopImmediatePropagation(); last = m.sub;
    const anchor = anchorOf(st, m), ring = ringOf(st, { ends: m.ends, anchor }); if (!ring) return;
    const cur = slot(st, ring, st.atoms.get(m.sub).pp).edge;
    done(moveVariable(K, m, cur + (e.key === "ArrowRight" ? 1 : -1)));
  }, true);
  // Ketcher's hover panel of an S-group shows «MZLAB_ENDPTS=ANY» or «MZLAB=+O»: our data, not something to read
  new (/** @type {any} */ (o.d.defaultView).MutationObserver)(() => {
    o.d.querySelectorAll('[class*="InfoPanel-module_infoPanel"]').forEach(e => { const h = /^\s*MZLAB/.test(e.textContent || ""); const el = /** @type {HTMLElement} */ (e); if ((el.style.display === "none") !== h) el.style.display = h ? "none" : ""; });
  }).observe(o.d.body, { childList: true, subtree: true, characterData: true });
  if (docEsc) document.removeEventListener("keydown", docEsc);
  docEsc = (/** @type {KeyboardEvent} */ e) => { if (e.key === "Escape" && on) set(false); };   // its own text: e2e_disegno_riprova_doppi counts it apart from the radical one
  document.addEventListener("keydown", docEsc);
  return {
    on: () => on,
    off: () => { if (on) set(false); },
    run: () => set(!on),
    /** the preview of a drag: substituent point and ring centre (Ketcher units), or null */
    ghost: () => drag && drag.ghost ? { at: drag.ghost, c: drag.c } : null,
    /** after a change of the drawing: a double variable bond on an atom without two H moves to one that has them */
    fit: () => { const K = o.K(); if (K && !drag) done(fitOrders(K).then(r => { if (r === "noH") o.note("draw.var.double"); })); },
  };
}
