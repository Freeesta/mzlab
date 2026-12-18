// @ts-check
// @ts-strict
// @ts-noany
// Twenty snow crystals, each drawn as one class of the Magono and Lee (1966) meteorological classification
// (J. Fac. Sci. Hokkaido Univ. Ser. VII 2(4), 321-335). Same 72 by 48 frame as the other seasonal forms.

/** Class code and the key of its name in lang/en/leaf-names.js, in drawing order. */
export const SNOW = ["P1a", "P1b", "P1c", "P1d", "P1e", "P1f", "P2a", "P2b", "P2c", "P2d", "P2e", "P2f", "P2g", "P3a", "P3b", "C1e", "C1f", "N1a", "CP1a", "C1d"];

const R = (/** @type {number} */ v) => Math.round(v * 10) / 10;
/** Rotation about the centre, arm axis pointing up. @param {number} a */
function rot(a, cx = 36, cy = 24) {
  const s = Math.sin(a), c = Math.cos(a);
  /** @param {number} x @param {number} y */
  return (x, y) => R(cx + x * c - y * s) + " " + R(cy + x * s + y * c);
}
const ARMS = [0, 1, 2, 3, 4, 5].map(k => rot(k * Math.PI / 3));
const SIDE = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].map(k => rot(k * Math.PI / 6));
const S60 = Math.sin(Math.PI / 3), C60 = .5;

/** @param {(x: number, y: number) => string} p @param {number} x1 @param {number} y1 @param {number} x2 @param {number} y2 */
const seg = (p, x1, y1, x2, y2) => "M" + p(x1, y1) + "L" + p(x2, y2);
/** Closed polygon from local points. @param {(x: number, y: number) => string} p @param {number[][]} pts */
const poly = (p, pts) => pts.map(([x, y], i) => (i ? "L" : "M") + p(x, y)).join("") + "Z";
/** Hexagon of radius r around local (0,-d), corner pointing along the arm. @param {number} d @param {number} r */
const hexAt = (d, r) => [0, 1, 2, 3, 4, 5].map(k => [r * Math.sin(k * Math.PI / 3), -d - r * Math.cos(k * Math.PI / 3)]);
/** Side branches at 60 degrees to the arm, pairs from the list [at, length]. */
/** @param {(x: number, y: number) => string} p @param {number[][]} list */
const twigs = (p, list) => list.map(([b, n]) => seg(p, 0, -b, -S60 * n, -b - C60 * n) + seg(p, 0, -b, S60 * n, -b - C60 * n)).join("");

/** @param {number} i @returns {{blade: string, veins: string}} */
function plane(i) {
  const code = SNOW[i];
  let blade = "", veins = "";
  const each = (/** @type {(p: (x: number, y: number) => string) => [string, string]} */ f, set = ARMS) => {
    for (const p of set) { const [b, v] = f(p); blade += b; veins += v; }
  };
  switch (code) {
    case "P1a":   // plain hexagonal plate, one inner step
      each(p => ["", ""]); blade = poly(ARMS[0], [[0, -16]]).slice(0, 0);
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -16)).join("") + "Z";
      veins = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -8)).join("") + "Z";
      break;
    case "P1b":   // six sector wedges split by thin gaps
      each(p => [poly(p, [[-1.4, -3], [-8.5, -19], [8.5, -19], [1.4, -3]]), seg(p, 0, -5, 0, -16)]);
      break;
    case "P1c":   // broad branches, tapered, with a short midrib
      each(p => [poly(p, [[-3, -4], [-5.5, -12], [-4, -20], [0, -22], [4, -20], [5.5, -12], [3, -4]]), seg(p, 0, -4, 0, -18)]);
      break;
    case "P1d":   // stellar crystal: slender arms, a little hexagon core, one pair of short hooks
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -6)).join("") + "Z";
      each(p => ["", seg(p, 0, -6, 0, -22) + twigs(p, [[13, 3]])]);
      break;
    case "P1e":   // ordinary dendrite: side branches along the arm
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -4)).join("") + "Z";
      each(p => ["", seg(p, 0, -4, 0, -22) + twigs(p, [[8, 5], [13, 5.5], [18, 4]])]);
      break;
    case "P1f":   // fernlike: dense side branches with their own shoots
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -3)).join("") + "Z";
      each(p => ["", seg(p, 0, -3, 0, -22) + twigs(p, [[6, 7], [10, 8], [14, 7], [18, 4.5]])]);
      break;
    case "P2a":   // stellar crystal with plates at the ends
      blade = ARMS.map(p => poly(p, hexAt(17.5, 4.5))).join("");
      each(p => ["", seg(p, 0, -3, 0, -13)]);
      break;
    case "P2b":   // stellar crystal with sector-like ends
      each(p => [poly(p, [[0, -13], [-6.5, -22], [6.5, -22]]), seg(p, 0, -3, 0, -13)]);
      break;
    case "P2c":   // dendritic crystal with plates at the ends
      blade = ARMS.map(p => poly(p, hexAt(18, 4))).join("");
      each(p => ["", seg(p, 0, -3, 0, -14) + twigs(p, [[6, 4.5], [10, 4]])]);
      break;
    case "P2d":   // dendritic crystal with sector-like ends
      each(p => [poly(p, [[0, -14], [-6, -22], [6, -22]]), seg(p, 0, -3, 0, -14) + twigs(p, [[6, 4.5], [10, 4]])]);
      break;
    case "P2e":   // hexagonal plate with simple extensions at its corners
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -10)).join("") + "Z";
      each(p => ["", seg(p, 0, -10, 0, -22)]);
      break;
    case "P2f":   // plate with sector-like extensions
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -9)).join("") + "Z" + ARMS.map(p => poly(p, [[0, -9], [-5.5, -22], [5.5, -22]])).join("");
      veins = ARMS.map(p => seg(p, 0, -9, 0, -20)).join("");
      break;
    case "P2g":   // plate with dendritic extensions
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -9)).join("") + "Z";
      each(p => ["", seg(p, 0, -9, 0, -22) + twigs(p, [[14, 4.5], [18, 3.5]])]);
      break;
    case "P3a":   // broad-branch crystal with twelve branches: six long, six short
      each(p => [poly(p, [[-2.6, -3], [-4.5, -12], [-3, -20], [0, -22], [3, -20], [4.5, -12], [2.6, -3]]), ""]);
      each(p => [poly(p, [[-1.4, -8], [-2.6, -12], [0, -16], [2.6, -12], [1.4, -8]]), ""], SIDE.filter((_, k) => k % 2));
      veins = ARMS.map(p => seg(p, 0, -4, 0, -19)).join("");
      break;
    default:      // P3b: dendritic crystal with twelve branches
      each(p => ["", seg(p, 0, -3, 0, -22) + twigs(p, [[9, 4.5], [14, 4]])]);
      each(p => ["", seg(p, 0, -3, 0, -14) + twigs(p, [[8, 3.5]])], SIDE.filter((_, k) => k % 2));
      blade = ARMS.map((p, k) => (k ? "L" : "M") + p(0, -3)).join("") + "Z";
  }
  return { blade, veins };
}

/** Side views of columns and needles lie along the horizontal axis. @param {number} i */
function prism(i) {
  const code = SNOW[i];
  if (code === "C1e")   // solid column: hexagonal prism seen from the side, two facet edges
    return { blade: "M10 17L16 14H56L62 17V31L56 34H16L10 31Z", veins: "M10 17L62 17M10 31L62 31M16 14V34M56 14V34" };
  if (code === "C1f")   // hollow column: an open pit at each end
    return { blade: "M10 17L16 14H56L62 17V31L56 34H16L10 31Z", veins: "M10 24H27M45 24H62M16 14L27 24L16 34M56 14L45 24L56 34M10 17L62 17M10 31L62 31" };
  if (code === "N1a")   // elementary needle: very long and thin, both ends pointed
    return { blade: "M4 24L12 22.2H60L68 24L60 25.8H12Z", veins: "M8 24H64" };
  if (code === "CP1a")  // column with a thin plate across each end, seen edge-on
    return { blade: "M22 17H50V31H22ZM17 7L20 6V42L17 41ZM52 6L55 7V41L52 42Z", veins: "M22 24H50M17 7V41M55 7V41" };
  // C1d hollow bullet: tapering to a point at one end, open at the flat end
  return { blade: "M14 14H44L62 24L44 34H14Z", veins: "M14 14L14 34M14 24H30M44 14V34M26 14L26 34" };
}

/** @param {number} i 0..19 */
export function snow(i) {
  return SNOW[i][0] === "P" ? plane(i) : prism(i);
}
