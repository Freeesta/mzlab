// @ts-check
// @ts-strict
// Brackets of a partial structure (a piece with a change whose position is unknown, «+O -H2»): square brackets around a set of points, the delta at the upper
// right (the lower right is where the editors write formula and mass), optional dashed bonds, and the variable bond of a substituent on «any ring atom». Pure SVG drawing,
// no editor behind it: the Disegno tab draws it over Ketcher (disegno-parziali.js) and mzFinder can draw the same on its own structures. Coordinates are in the
// units of the SVG that receives the group.

/** @typedef {{ x: number, y: number }} Pt */
/** @typedef {{ x1: number, y1: number, x2: number, y2: number }} Seg */
/** @typedef {"square" | "round" | "curly"} Shape */
/** @typedef {{ text?: string, dashed?: Seg[], color?: string, size?: number, pad?: number, shape?: Shape, extent?: { x0: number, y0: number, x1: number, y1: number } | null }} BracketOpts */

/** the kinds of brackets the student can choose (the keys of lang/ are «draw.brk.<shape>») */
export const SHAPES = /** @type {Shape[]} */ (["square", "round", "curly"]);

const NS = "http://www.w3.org/2000/svg";

/** the box of the brackets: the points plus `pad` on every side */
export function bracketBox(/** @type {Pt[]} */ pts, pad = 16) {
  const xs = pts.map(p => p.x), ys = pts.map(p => p.y);
  return { x0: Math.min(...xs) - pad, y0: Math.min(...ys) - pad, x1: Math.max(...xs) + pad, y1: Math.max(...ys) + pad };
}

/** path of the left and the right bracket of `shape` around the box `b`; `arm` is how far the ends reach inwards */
export function bracketPath(/** @type {Shape} */ shape, /** @type {{ x0: number, y0: number, x1: number, y1: number }} */ b, /** @type {number} */ arm) {
  const f = (/** @type {number} */ v) => v.toFixed(1), ym = (b.y0 + b.y1) / 2;
  if (shape === "round") {            // ( ): a quadratic arc, the middle bulges outwards by about `arm`
    const a = arm * 1.1;
    return `M${f(b.x0 + a)},${f(b.y0)}Q${f(b.x0 - a * 0.7)},${f(ym)} ${f(b.x0 + a)},${f(b.y1)}M${f(b.x1 - a)},${f(b.y0)}Q${f(b.x1 + a * 0.7)},${f(ym)} ${f(b.x1 - a)},${f(b.y1)}`;
  }
  if (shape === "curly") {            // { }: two rounded corners and a point in the middle
    const a = arm * 0.8, side = (/** @type {number} */ x, /** @type {number} */ d) =>        // d = +1 left bracket (opens to the right), -1 right bracket
      `M${f(x + d * a)},${f(b.y0)}Q${f(x)},${f(b.y0)} ${f(x)},${f(b.y0 + a)}L${f(x)},${f(ym - a)}Q${f(x)},${f(ym)} ${f(x - d * a)},${f(ym)}Q${f(x)},${f(ym)} ${f(x)},${f(ym + a)}L${f(x)},${f(b.y1 - a)}Q${f(x)},${f(b.y1)} ${f(x + d * a)},${f(b.y1)}`;
    return side(b.x0, 1) + side(b.x1, -1);
  }
  return `M${f(b.x0 + arm)},${f(b.y0)}H${f(b.x0)}V${f(b.y1)}H${f(b.x0 + arm)}M${f(b.x1 - arm)},${f(b.y0)}H${f(b.x1)}V${f(b.y1)}H${f(b.x1 - arm)}`;
}

/**
 * Appends to `g` the brackets around `pts`, the text and the dashed bonds; returns the group made (class «mz-parentesi»). Nothing for an empty `pts`.
 * @returns {SVGGElement | null}
 */
export function drawBrackets(/** @type {Element} */ g, /** @type {Pt[]} */ pts, /** @type {BracketOpts} */ o = {}) {
  if (!pts.length) return null;
  const doc = g.ownerDocument, color = o.color || "#3b3b3b", size = o.size || 13, b = bracketBox(pts, o.pad ?? size * 1.2), arm = Math.max(5, size * 0.45);
  if (o.extent) { const gap = 3, e = o.extent; b.x0 = Math.min(b.x0, e.x0 - gap); b.y0 = Math.min(b.y0, e.y0 - gap); b.x1 = Math.max(b.x1, e.x1 + gap); b.y1 = Math.max(b.y1, e.y1 + gap); }   // the drawn labels (H3C, CH3) lie inside, not under, the brackets
  const el = (/** @type {string} */ tag, /** @type {Record<string, string | number>} */ at) => {
    const e = doc.createElementNS(NS, tag); for (const [k, v] of Object.entries(at)) e.setAttribute(k, String(v)); return e;
  };
  const grp = /** @type {SVGGElement} */ (el("g", { class: "mz-parentesi", fill: "none", stroke: color, "stroke-width": 1.4 }));
  const f = (/** @type {number} */ v) => v.toFixed(1);
  grp.appendChild(el("path", { d: bracketPath(o.shape || "square", b, arm) }));
  for (const s of o.dashed || []) grp.appendChild(el("line", { x1: f(s.x1), y1: f(s.y1), x2: f(s.x2), y2: f(s.y2), "stroke-dasharray": "4 3" }));
  if (o.text) {
    const t = el("text", { x: f(b.x1 + 3), y: f(b.y0 + size * 0.8), fill: color, stroke: "none", "font-size": size, "font-family": "Arial, sans-serif" });
    t.textContent = o.text; grp.appendChild(t);
  }
  g.appendChild(grp);
  return grp;
}

/**
 * A multicentre attachment (the substituent on «any of these atoms», V3000 ENDPTS), drawn as ChemDraw's variable bond: a plain bond from the substituent atom
 * `sub` into the ring, to `o.centre` (where it stops inside the ring; the centre of `ends` when not given), and, when the candidates are only some of the ring atoms
 * (`o.circles`), a small open circle on each of them. `o.gap` leaves the label of the substituent free; `o.width` matches the editor's bonds. Returns the group made (class «mz-multicentro»);
 * nothing with fewer than two candidates.
 * @returns {SVGGElement | null}
 */
export function drawMulticenter(/** @type {Element} */ g, /** @type {Pt} */ sub, /** @type {Pt[]} */ ends, /** @type {{ color?: string, r?: number, centre?: Pt, circles?: boolean, gap?: number, width?: number, order?: number, halo?: string, pad?: number }} */ o = {}) {
  if (ends.length < 2) return null;
  const doc = g.ownerDocument, color = o.color || "#3b3b3b", r = o.r || 4, f = (/** @type {number} */ v) => v.toFixed(1);
  const c = o.centre || { x: ends.reduce((s, p) => s + p.x, 0) / ends.length, y: ends.reduce((s, p) => s + p.y, 0) / ends.length };
  const l = Math.hypot(c.x - sub.x, c.y - sub.y) || 1, k = Math.min(o.gap || 0, l / 2) / l, s0 = { x: sub.x + (c.x - sub.x) * k, y: sub.y + (c.y - sub.y) * k };
  const grp = /** @type {SVGGElement} */ (doc.createElementNS(NS, "g"));
  grp.setAttribute("class", "mz-multicentro"); grp.setAttribute("fill", "none"); grp.setAttribute("stroke", color); grp.setAttribute("stroke-width", String(o.width || 1.4));
  const add = (/** @type {string} */ tag, /** @type {Record<string, string>} */ at) => { const e = doc.createElementNS(NS, tag); for (const [k2, v] of Object.entries(at)) e.setAttribute(k2, v); grp.appendChild(e); };
  // a double bond (=O on a variable bond) is two lines, as the editor draws it
  const sh = (o.order === 2 ? [-1, 1] : [0]).map(t => t * (o.width || 1.4) * 1.8), nx = -(c.y - sub.y) / l, ny = (c.x - sub.x) / l;
  // a margin in the background colour under the bond, where it crosses the ring bond: the substituent reads clearly (class mz-halo: a transparent export drops it)
  if (o.halo) add("line", { class: "mz-halo", x1: f(s0.x), y1: f(s0.y), x2: f(c.x), y2: f(c.y), stroke: o.halo, "stroke-width": f((o.width || 1.4) * (o.order === 2 ? 4.6 : 1) + 2 * (o.pad ?? 2.4)), "stroke-linecap": "butt" });
  for (const t of sh) add("line", { x1: f(s0.x + nx * t), y1: f(s0.y + ny * t), x2: f(c.x + nx * t), y2: f(c.y + ny * t), "stroke-linecap": "round" });
  if (o.circles !== false) for (const p of ends) add("circle", { cx: f(p.x), cy: f(p.y), r: String(r) });
  g.appendChild(grp);
  return grp;
}
