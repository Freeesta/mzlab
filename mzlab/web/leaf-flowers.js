// @ts-check
// @ts-strict
// @ts-noany
// Twenty spring flowers, each drawn from a different real plant species, in the 72 by 48 frame. Top views are centred on (36,24);
// side views stand on the bottom edge. Stylised from standard flora descriptions (petal count, outline, notch, tube, spur), not traced.

/** Scientific name, part drawn and the key slug of the common name in lang/en/leaf-names.js, in drawing order. */
export const FLOWERS = [
  ["Bellis perennis", "flower head", "commonDaisy"], ["Taraxacum officinale", "flower head", "dandelion"], ["Anemone nemorosa", "flower", "woodAnemone"],
  ["Primula vulgaris", "flower", "primrose"], ["Viola odorata", "flower", "sweetViolet"], ["Ficaria verna", "flower", "lesserCelandine"],
  ["Crocus vernus", "flower", "springCrocus"], ["Galanthus nivalis", "flower", "snowdrop"], ["Narcissus pseudonarcissus", "flower", "wildDaffodil"],
  ["Tulipa sylvestris", "flower", "woodlandTulip"], ["Hyacinthoides non-scripta", "inflorescence", "bluebell"], ["Muscari armeniacum", "inflorescence", "grapeHyacinth"],
  ["Convallaria majalis", "inflorescence", "lilyOfTheValley"], ["Prunus avium", "flower", "wildCherry"], ["Cardamine pratensis", "flower", "ladysSmock"],
  ["Caltha palustris", "flower", "marshMarigold"], ["Magnolia × soulangeana", "flower", "saucerMagnolia"], ["Forsythia × intermedia", "flower", "forsythia"],
  ["Lamium album", "flower", "whiteDeadNettle"], ["Aquilegia vulgaris", "flower", "columbine"]
];

const R = (/** @type {number} */ v) => Math.round(v * 10) / 10;
const P = (/** @type {number} */ x, /** @type {number} */ y) => R(x) + " " + R(y);

/** One petal as a closed outline. @param {number} ang degrees, 0 = up @param {number} r0 start radius @param {number} len @param {number} wid half width
 * @param {{shape?: "oval" | "narrow" | "notch" | "round" | "point", cx?: number, cy?: number, notch?: number}} [o] */
function petal(ang, r0, len, wid, o = {}) {
  const cx = o.cx ?? 36, cy = o.cy ?? 24, a = ang * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
  /** @param {number} u @param {number} v */
  const T = (u, v) => P(cx + (r0 + u * len) * s + v * c, cy - (r0 + u * len) * c + v * s);
  const shape = o.shape ?? "oval";
  const prof = (/** @type {number} */ u) => shape === "narrow" ? Math.sin(Math.PI * Math.pow(u, .7)) * (1 - .3 * u) : shape === "point" ? Math.sin(Math.PI * Math.pow(u, .75)) * (1 - u * .35)
    : shape === "round" ? Math.sqrt(Math.max(0, 1 - Math.pow(2 * u - 1, 2))) * (.8 + .2 * u) : Math.sin(Math.PI * Math.pow(u, .85)) ;
  const up = [], dn = [];
  for (let i = 0; i <= 10; i++) { const u = i / 10, h = wid * prof(u); up.push(T(u, h)); dn.push(T(u, -h)); }
  if (o.notch) { up[10] = T(1 - o.notch, wid * .15); dn[10] = T(1 - o.notch, -wid * .15); return "M" + up.join("L") + "L" + T(1 - o.notch * 1.4, 0) + "L" + dn.reverse().join("L") + "Z"; }
  return "M" + up.join("L") + "L" + dn.reverse().join("L") + "Z";
}
const ring = (/** @type {number} */ n, /** @type {(a: number, k: number) => string} */ f, off = 0) => Array.from({ length: n }, (_, k) => f(off + 360 * k / n, k)).join("");
const disc = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ r) => `M${P(x - r, y)}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;
const dots = (/** @type {number} */ n, /** @type {number} */ r, /** @type {number} */ d, cx = 36, cy = 24) => ring(n, a => disc(cx + r * Math.sin(a * Math.PI / 180), cy - r * Math.cos(a * Math.PI / 180), d));
const seg = (/** @type {number[][]} */ p) => p.map(([x, y], i) => (i ? "L" : "M") + P(x, y)).join("");
/** Curve through points with quadratic smoothing. @param {number[][]} p */
const curve = p => "M" + P(...p[0]) + p.slice(1).map(([x, y]) => "L" + P(x, y)).join("");

/** @param {number} i 0..19 */
export function flowerOf(i) {
  switch (i) {
    case 0: return { blade: ring(22, a => petal(a, 5.5, 17, 1.5, { shape: "narrow" })), veins: disc(36, 24, 5) + disc(36, 24, 2) }; // Bellis perennis
    case 1: return { blade: ring(24, (a, k) => petal(a, 4, k % 2 ? 15 : 19, .85, { shape: "narrow" })), veins: disc(36, 24, 3) }; // Taraxacum officinale
    case 2: return { blade: ring(7, a => petal(a, 4, 19, 6.6, { shape: "oval" })), veins: dots(14, 5, .8) + disc(36, 24, 2.4) }; // Anemone nemorosa
    case 3: return { blade: ring(5, a => petal(a, 2.5, 19.5, 9.5, { shape: "round", notch: .22 })), veins: ring(5, a => seg([[36 + 3 * Math.sin(a * Math.PI / 180), 24 - 3 * Math.cos(a * Math.PI / 180)], [36 + 11 * Math.sin(a * Math.PI / 180), 24 - 11 * Math.cos(a * Math.PI / 180)]]), 0) + disc(36, 24, 2.8) }; // Primula vulgaris
    case 4: { // Viola odorata: two upper, two lateral, one lower petal
      const b = petal(-22, 3, 18, 6.2, { shape: "round" }) + petal(22, 3, 18, 6.2, { shape: "round" }) + petal(-78, 3, 17, 5.8, { shape: "round" }) + petal(78, 3, 17, 5.8, { shape: "round" }) + petal(180, 2, 19, 7.8, { shape: "round" });
      return { blade: b, veins: "M36 24L36 36M36 24L30 33M36 24L42 33" + disc(36, 24, 2.2) };
    }
    case 5: return { blade: ring(9, a => petal(a, 3.5, 18.5, 3.7, { shape: "narrow" })), veins: dots(10, 5.4, .6) + disc(36, 24, 3) }; // Ficaria verna
    case 6: return { blade: "M28 46L29 30Q26 20 31 10L36 5L41 10Q46 20 43 30L44 46ZM36 5Q33 18 36 30Q39 18 36 5Z", veins: "M31 10Q29 20 33 30M41 10Q43 20 39 30M36 13V26M36 46V36" }; // Crocus vernus, goblet
    case 7: { // Galanthus nivalis: nodding, three long outer tepals and a short notched inner ring
      const o = { cx: 40, cy: 12 };
      return { blade: petal(195, 0, 23, 5.2, { ...o, shape: "oval" }) + petal(165, 0, 23, 5.2, { ...o, shape: "oval" }) + petal(180, 0, 25, 6, { ...o, shape: "oval" }) + petal(180, 17, 9, 3.4, { ...o, shape: "round", notch: .3 }),
        veins: "M18 47Q18 12 30 6Q40 2 40 12M40 12V34" };
    }
    case 8: { // Narcissus pseudonarcissus: six pointed tepals and a frilled trumpet
      const rim = Array.from({ length: 48 }, (_, k) => { const t = k / 48 * 2 * Math.PI, r = 8.4 + 1.1 * Math.sin(t * 8); return P(36 + r * Math.cos(t), 24 + r * Math.sin(t)); });
      return { blade: ring(6, a => petal(a, 4, 20, 6.4, { shape: "point" })) + "M" + rim.join("L") + "Z", veins: disc(36, 24, 5.8) + disc(36, 24, 1.6) };
    }
    case 9: { // Tulipa sylvestris: cup of pointed tepals on a stem
      const o = { cx: 36, cy: 36, shape: /** @type {const} */ ("point") };
      return { blade: petal(-24, 0, 26, 7.2, o) + petal(24, 0, 26, 7.2, o) + petal(0, 0, 30, 8.4, o), veins: "M36 36V47M36 36V10M30 36Q26 24 24 18M42 36Q46 24 48 18" };
    }
    case 10: { // Hyacinthoides non-scripta: arching stem, bells on one side only
      const pts = [[19, 15], [27, 10.5], [36, 9], [45, 10], [53, 14]];
      return { blade: pts.map(([x, y], k) => petal(180 + 8 * (k - 2), 0, 11 - k * .3, 3.4, { cx: x, cy: y, shape: "round" })).join("") + disc(60, 20, 1.6),
        veins: "M12 47Q12 10 38 7Q56 6 60 18" + pts.map(([x, y]) => `M${P(x - 4, y + 11)}Q${P(x, y + 13)} ${P(x + 4, y + 11)}`).join("") };
    }
    case 11: { // Muscari armeniacum: dense spike of small urns, paler sterile tip
      let b = "";
      for (let k = 0; k < 11; k++) for (const sg of [-1, 1]) {
        const x = 24 + k * 4, y = 24 + sg * (k % 2 ? 4.4 : 3.4), r = k > 8 ? 1.9 : 2.7;
        b += `M${P(x - r, y)}a${r} ${r * 1.4} 0 1 0 ${2 * r} 0a${r} ${r * 1.4} 0 1 0 ${-2 * r} 0Z`;
      }
      return { blade: b, veins: "M3 29Q12 27 24 24H66M5 36Q18 34 22 26M5 22Q18 18 22 23" };
    }
    case 12: { // Convallaria majalis: arching stem, a leaf, scalloped round bells
      const pts = [[22, 17], [30, 12], [38, 11], [46, 13], [53, 18]];
      let b = "M4 47Q0 30 12 16Q13 32 18 47Z";
      for (const [x, y] of pts) b += petal(180, 0, 10, 4.3, { cx: x, cy: y + 1, shape: "round" }) + `M${P(x - 4.6, y + 10)}L${P(x - 2.4, y + 12)}L${P(x, y + 10.4)}L${P(x + 2.4, y + 12)}L${P(x + 4.6, y + 10)}`;
      return { blade: b, veins: "M20 47Q20 14 40 9Q52 8 58 22" + pts.map(([x, y]) => `M${P(x, y)}V${P(x, y + 2)}`).join("") };
    }
    case 13: return { blade: ring(5, a => petal(a, 2, 19.5, 9.8, { shape: "round", notch: .1 }), 0), veins: dots(18, 6, .55) + dots(8, 3, .5) + disc(36, 24, 1.6) }; // Prunus avium
    case 14: return { blade: ring(4, a => petal(a, 2.5, 18.5, 8.8, { shape: "oval" }), 0), veins: ring(4, a => `M36 24L${P(36 + 14 * Math.sin(a * Math.PI / 180), 24 - 14 * Math.cos(a * Math.PI / 180))}`) + dots(6, 4, .8) + disc(36, 24, 1.6) }; // Cardamine pratensis
    case 15: return { blade: ring(5, a => petal(a, 1, 17, 12.4, { shape: "round" }), 18), veins: dots(22, 5, .55) + dots(11, 2.6, .5) }; // Caltha palustris
    case 16: { // Magnolia x soulangeana: wide cup of broad tepals on a thick twig
      const o = { cx: 36, cy: 38, shape: /** @type {const} */ ("oval") };
      return { blade: [-62, -36, 36, 62, -14, 14].map(a => petal(a, 0, 27, 9.2, o)).join("") + `M${P(32, 14)}Q${P(36, 8)} ${P(40, 14)}L${P(40, 30)}L${P(32, 30)}Z`, veins: "M2 44Q20 42 36 38M36 38V28M32 14V30M40 14V30" };
    }
    case 17: return { blade: ring(4, a => petal(a, 3, 20, 4.8, { shape: "narrow" }), 8) + disc(36, 24, 3), veins: ring(4, a => `M36 24L${P(36 + 17 * Math.sin((a + 8) * Math.PI / 180), 24 - 17 * Math.cos((a + 8) * Math.PI / 180))}`) + "M36 24L36 19" }; // Forsythia x intermedia
    case 18: return { blade: "M6 36Q18 34 28 31Q34 10 56 19Q62 23 55 27Q46 26 46 30Q62 31 64 39Q52 45 44 39Q36 35 28 41Q16 42 6 36Z", veins: "M6 36L28 36M28 31Q38 22 52 22M46 34Q52 38 60 40M6 36L3 30M6 36L3 42M10 36L7 31" }; // Lamium album
    default: { // Aquilegia vulgaris: five pointed sepals, five short petals each with a hooked spur
      const spurs = ring(5, a => { const t = (a + 36) * Math.PI / 180, x = (r, d) => P(36 + r * Math.sin(t) + d * Math.cos(t), 24 - r * Math.cos(t) + d * Math.sin(t)); return `M${x(10, 0)}Q${x(16, 1)} ${x(19, 5)}`; });
      return { blade: ring(5, a => petal(a, 3, 21, 5.6, { shape: "point" })) + ring(5, a => petal(a + 36, 2, 10, 4.4, { shape: "round" })), veins: spurs + dots(10, 3, .45) };
    }
  }
}
