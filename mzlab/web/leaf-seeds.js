// @ts-check
// @ts-strict
// @ts-noany
// Twenty wind-dispersed diaspores of twenty plant species, in the 72 by 48 frame, long axis horizontal. The part is named in the label:
// a samara or an achene is a fruit, not a seed. Stylised from flora descriptions (wing, pappus, plume, tuft), not traced.

/** Scientific name, part drawn and the key slug of the common name in lang/en/leaf-names.js, in drawing order. */
export const SEEDS = [
  ["Taraxacum officinale", "achene with pappus", "dandelion"], ["Tragopogon pratensis", "achene with pappus", "goatsBeard"], ["Cirsium arvense", "achene with pappus", "creepingThistle"],
  ["Chamaenerion angustifolium", "seed with hair tuft", "fireweed"], ["Salix alba", "seed with hair tuft", "whiteWillow"], ["Asclepias syriaca", "seed with silky hairs", "commonMilkweed"],
  ["Typha latifolia", "achene with stalk hairs", "broadleafCattail"], ["Clematis vitalba", "achene with feathery style", "travellersJoy"],
  ["Betula pendula", "winged nutlet", "silverBirch"], ["Acer pseudoplatanus", "double samara", "sycamore"], ["Acer campestre", "double samara", "fieldMaple"],
  ["Fraxinus excelsior", "samara", "commonAsh"], ["Ulmus glabra", "samara", "wychElm"], ["Carpinus betulus", "nutlet with bract", "hornbeam"],
  ["Tilia cordata", "nutlets with bract", "smallLeavedLime"], ["Pinus sylvestris", "winged seed", "scotsPine"], ["Picea abies", "winged seed", "norwaySpruce"],
  ["Ailanthus altissima", "samara", "treeOfHeaven"], ["Liriodendron tulipifera", "samara", "tuliptree"], ["Catalpa speciosa", "seed with fringed ends", "northernCatalpa"]
];

const R = (/** @type {number} */ v) => Math.round(v * 10) / 10;
const P = (/** @type {number} */ x, /** @type {number} */ y) => R(x) + " " + R(y);
const L = (/** @type {number} */ x1, /** @type {number} */ y1, /** @type {number} */ x2, /** @type {number} */ y2) => `M${P(x1, y1)}L${P(x2, y2)}`;
const ell = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ rx, /** @type {number} */ ry) => `M${P(x - rx, y)}a${R(rx)} ${R(ry)} 0 1 0 ${R(2 * rx)} 0a${R(rx)} ${R(ry)} 0 1 0 ${R(-2 * rx)} 0Z`;

/** Hairs radiating from a point. @param {number} cx @param {number} cy @param {number} n @param {number} len @param {number} spread degrees @param {number} [barb] barb length for plumose hairs */
function fan(cx, cy, n, len, spread, barb = 0, dir = 1) {
  let v = "";
  for (let k = 0; k < n; k++) {
    const a = (-spread / 2 + spread * k / (n - 1)) * Math.PI / 180, x = cx + dir * len * Math.cos(a), y = cy + len * Math.sin(a);
    v += L(cx, cy, x, y);
    if (barb) for (const f of [.45, .7]) {
      const bx = cx + dir * len * f * Math.cos(a), by = cy + len * f * Math.sin(a);
      v += L(bx, by, bx + dir * barb * Math.cos(a - .9), by + barb * Math.sin(a - .9)) + L(bx, by, bx + dir * barb * Math.cos(a + .9), by + barb * Math.sin(a + .9));
    }
  }
  return v;
}
/** A wing as a closed lens from the seed outwards. @param {number} x0 @param {number} y0 @param {number} ang degrees @param {number} len @param {number} wid half width @param {number} [lean] share of the length where it is widest */
function wing(x0, y0, ang, len, wid, lean = .6) {
  const a = ang * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
  const T = (/** @type {number} */ u, /** @type {number} */ v) => P(x0 + u * c - v * s, y0 + u * s + v * c);
  return `M${T(0, 0)}C${T(len * lean * .4, -wid * 1.2)} ${T(len * lean, -wid * 1.15)} ${T(len, -wid * .35)}Q${T(len * 1.04, 0)} ${T(len, wid * .3)}C${T(len * lean, wid * .9)} ${T(len * lean * .4, wid * .7)} ${T(0, 0)}Z`;
}

/** @param {number} i 0..19 */
export function seedOf(i) {
  switch (i) {
    case 0: return { blade: ell(12, 24, 5, 2) + "M17 24H30", veins: fan(30, 24, 13, 31, 88) + ell(30, 24, 1.3, 1.3) }; // dandelion
    case 1: return { blade: ell(10, 24, 6, 1.8) + "M16 24H24", veins: fan(24, 24, 11, 38, 62, 3.2) }; // goat's beard, long beak and plumose pappus
    case 2: return { blade: ell(12, 24, 4, 2.2), veins: fan(18, 24, 11, 40, 62, 3) + "M12 22V26" }; // creeping thistle
    case 3: return { blade: ell(16, 24, 3.4, 1.4), veins: fan(20, 24, 9, 46, 40) }; // fireweed: hairs from one end
    case 4: return { blade: ell(12, 24, 2.4, 1.2), veins: fan(15, 24, 11, 52, 38) }; // willow
    case 5: return { blade: ell(18, 24, 8, 5.6), veins: fan(26, 24, 15, 40, 60) + "M12 24H25" }; // milkweed: flat seed, large silky coma
    case 6: return { blade: ell(12, 24, 3.4, 1.2), veins: fan(16, 24, 9, 46, 56) + "M4 24H9" }; // cattail
    case 7: return { blade: ell(10, 24, 3.2, 1.6), veins: "M13 24Q28 14 40 24Q50 32 64 22M15 23Q30 32 42 22Q52 14 66 26" + fan(50, 24, 7, 14, 120, 2) }; // old man's beard
    case 8: return { blade: ell(28, 24, 3, 4.4) + wing(30, 21, -80, 19, 6.4, .55) + wing(30, 27, 80, 19, 6.4, .55), veins: "M30 21V4M30 27V44M30 20L40 24M30 28L40 24" }; // birch: nutlet with two lateral wings
    case 9: return { blade: ell(18, 24, 3.4, 4.6) + wing(16, 21, -22, 38, 6.6, .45) + wing(16, 27, 22, 38, 6.6, .45), veins: "M18 20Q36 10 52 9M18 28Q36 38 52 39M16 21V27" }; // sycamore: V of wings
    case 10: return { blade: ell(36, 24, 3.8, 3) + wing(37, 24, 0, 30, 7.4, .5) + wing(35, 24, 180, 30, 7.4, .5), veins: "M38 20Q52 16 66 22M34 20Q20 16 6 22M36 22V26" }; // field maple: wings in line
    case 11: return { blade: ell(18, 24, 8, 2.6) + `M24 22Q40 18 64 22Q68 24 64 26Q40 30 24 26Z`, veins: "M10 24H64M24 22V26" }; // ash: seed body continues into a long blade
    case 12: return { blade: "M36 6C50 6 62 12 62 24C62 36 50 42 36 42C22 42 10 36 10 24C10 12 22 6 36 6ZM62 24L56 24", veins: ell(36, 24, 5, 7.4) + "M62 20L58 24L62 28" }; // wych elm: round wing, apical notch
    case 13: return { blade: ell(12, 24, 3, 3.6) + "M12 24Q20 22 26 10Q32 4 38 12Q40 20 38 24Q40 28 38 36Q32 44 26 38Q20 26 12 24Z" + "M38 24Q48 20 60 24Q48 28 38 24Z", veins: "M14 24H38M20 23Q26 16 30 9M20 25Q26 32 30 39" }; // hornbeam: three-lobed bract
    case 14: return { blade: "M6 26Q34 18 64 22Q66 24 64 26Q34 32 6 26ZM36 28" + ell(34, 29, 2.6, 2.6) + ell(41, 29, 2.6, 2.6) + ell(37.5, 33, 2.6, 2.6), veins: "M6 26H64M36 27V24" }; // lime: strap bract carrying the nutlets
    case 15: return { blade: ell(12, 24, 4.4, 3.2) + "M16 22Q32 17 52 16Q66 15 64 22Q60 28 40 27Q26 27 16 26Z", veins: "M14 24Q34 22 62 20M16 25H36" }; // Scots pine
    case 16: return { blade: ell(14, 24, 4, 3) + "M18 21Q36 6 56 18Q62 24 56 30Q36 42 18 27Z", veins: "M18 24H58M22 22Q38 14 52 20M22 26Q38 34 52 28" }; // Norway spruce: broad wing
    case 17: return { blade: "M4 20Q34 12 68 22Q34 36 4 28Z" + ell(36, 24, 3, 2.6), veins: "M4 24Q36 20 68 22M36 17Q40 24 36 31" }; // tree of heaven
    case 18: return { blade: "M10 22Q12 20 16 22L66 23Q68 24 66 25L16 26Q12 28 10 26Z" + ell(13, 24, 4, 2.4), veins: "M16 24H66M16 22V26" }; // tulip tree: narrow samara
    default: return { blade: ell(36, 24, 13, 3), veins: fan(23, 24, 9, 17, 90, 0, -1) + fan(49, 24, 9, 17, 90) }; // catalpa: flat seed fringed at both ends
  }
}
