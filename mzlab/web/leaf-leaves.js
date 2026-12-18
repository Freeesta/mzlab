// @ts-check
// @ts-strict
// @ts-noany
// Twenty autumn leaves, each drawn from a different real tree species, in the 72 by 48 frame (base on the left, tip to the right).
// The silhouettes carry the features that tell the species apart: outline, lobes, margin, base and compound layout. They are
// stylised drawings from descriptions in standard floras, not traced from specimens.

/** Scientific name, part drawn and the key slug of the common name in lang/en/leaf-names.js, in drawing order. */
export const LEAVES = [
  ["Ginkgo biloba", "leaf blade", "ginkgo"], ["Acer platanoides", "leaf blade", "norwayMaple"], ["Acer palmatum", "leaf blade", "japaneseMaple"],
  ["Quercus robur", "leaf blade", "pedunculateOak"], ["Quercus rubra", "leaf blade", "northernRedOak"], ["Fagus sylvatica", "leaf blade", "europeanBeech"],
  ["Betula pendula", "leaf blade", "silverBirch"], ["Populus tremula", "leaf blade", "aspen"], ["Liquidambar styraciflua", "leaf blade", "sweetgum"],
  ["Platanus × hispanica", "leaf blade", "londonPlane"], ["Tilia cordata", "leaf blade", "smallLeavedLime"], ["Ulmus minor", "leaf blade", "fieldElm"],
  ["Castanea sativa", "leaf blade", "sweetChestnut"], ["Salix alba", "leaf blade", "whiteWillow"], ["Olea europaea", "leaf blade", "olive"],
  ["Liriodendron tulipifera", "leaf blade", "tulipTree"], ["Carpinus betulus", "leaf blade", "hornbeam"], ["Corylus avellana", "leaf blade", "hazel"],
  ["Aesculus hippocastanum", "compound leaf", "horseChestnut"], ["Sorbus aucuparia", "compound leaf", "rowan"]
];

const R = (/** @type {number} */ v) => Math.round(v * 10) / 10;
const pt = (/** @type {number} */ x, /** @type {number} */ y) => R(x) + " " + R(y);
const line = (/** @type {number[][]} */ p) => p.map(([x, y], i) => (i ? "L" : "M") + pt(x, y)).join("");

/** Saw-tooth in [0,1) with k teeth over t in [0,1]. @param {number} t @param {number} k */
const saw = (t, k) => { const u = t * k; return u - Math.floor(u); };

/** Simple leaf from a half-width profile along the axis.
 * @param {number} x0 @param {number} x1 @param {(t: number) => number} w @param {{teeth?: number, amp?: number, top?: number, veins?: number, notch?: number}} [o] */
function simple(x0, x1, w, o = {}) {
  const N = 44, up = [], dn = [];
  for (let i = 0; i <= N; i++) {
    const t = i / N, x = x0 + (x1 - x0) * t;
    let h = w(t);
    if (o.teeth && h > 1) h *= 1 + (o.amp ?? .09) * (saw(t, o.teeth) - .5) * 2;
    up.push([x, 24 - h * (o.top ?? 1)]); dn.push([x, 24 + h]);
  }
  if (o.notch) { up[0][1] -= 0; up.unshift([x0 - o.notch * .2, 24 - 2]); dn.unshift([x0 - o.notch * .2, 24 + 2]); }
  const blade = line(up) + line(dn.reverse()).replace("M", "L") + "Z";
  let veins = `M3 25Q9 24 ${x0} 24H${R(x1 - 2)}`;
  const n = o.veins ?? 6;
  for (let k = 1; k <= n; k++) {
    const t = .08 + .8 * (k - 1) / Math.max(1, n - 1) * .9, x = x0 + (x1 - x0) * t, h = w(Math.min(1, t + .14)) * .82;
    veins += `M${R(x)} 24L${R(x + (x1 - x0) * .13)} ${R(24 - h * (o.top ?? 1))}M${R(x)} 24L${R(x + (x1 - x0) * .13)} ${R(24 + h)}`;
  }
  return { blade, veins };
}

/** Radial outline around the base point: lobes at angles (degrees) with a reach, the rest at a floor radius.
 * @param {number[][]} lobes [angle, reach, halfWidthDeg] @param {number} floor @param {{teeth?: number, round?: number, sweep?: number, cx?: number}} [o] */
function palm(lobes, floor, o = {}) {
  const cx = o.cx ?? 17, sweep = o.sweep ?? 118, pts = [];
  for (let a = -sweep; a <= sweep; a += 2) {
    let r = floor * Math.min(1, 1 - (Math.max(0, Math.abs(a) - 88) / 40) * .5);
    for (const [ang, reach, hw] of lobes) {
      const f = Math.max(0, 1 - Math.abs(a - ang) / hw);
      r = Math.max(r, floor + (reach - floor) * Math.pow(f, o.round ?? 1));
    }
    if (o.teeth) r *= 1 + .04 * (saw(a / 360 + 1, o.teeth) - .5) * 2;
    const th = a * Math.PI / 180;
    pts.push([cx + r * Math.cos(th), 24 + r * Math.sin(th)]);
  }
  const blade = "M" + pt(cx, 24) + pts.map(([x, y]) => "L" + pt(x, y)).join("") + "Z";
  const veins = `M3 25Q9 24 ${cx} 24` + lobes.map(([ang, reach]) => {
    const th = ang * Math.PI / 180;
    return `M${cx} 24L${pt(cx + (reach - 2) * Math.cos(th), 24 + (reach - 2) * Math.sin(th))}`;
  }).join("");
  return { blade, veins };
}

/** Pinnately lobed leaf: the half width follows an envelope times a lobe wave. @param {number} k lobes per side
 * @param {(t: number) => number} env @param {number} floor depth of the sinus as a share of the envelope @param {boolean} sharp */
function lobed(k, env, floor, sharp) {
  return simple(16, 68, t => {
    const u = (t * k) % 1, wave = sharp ? 1 - Math.abs(2 * u - 1) : Math.abs(Math.sin(Math.PI * t * k));
    return env(t) * (floor + (1 - floor) * (sharp ? wave : Math.pow(wave, .55)));
  }, { veins: k });
}

/** Leaflets along (pinnate) or around (palmate) the point of attachment. @param {number[][]} leaflets [angle, length, width, offset along the axis] @param {number} cx */
function leaflets(leaflets, cx) {
  let blade = "", veins = `M3 25Q9 24 ${cx} 24`;
  for (const [ang, len, wid, ox = 0] of leaflets) {
    veins += ox ? `M${cx} 24H${cx + ox}` : "";
    const th = ang * Math.PI / 180, c = Math.cos(th), s = Math.sin(th);
    /** @param {number} u @param {number} v */
    const P = (u, v) => pt(cx + ox + u * c - v * s, 24 + u * s + v * c);
    blade += `M${P(2, 0)}C${P(len * .15, -wid)} ${P(len * .65, -wid * .9)} ${P(len, 0)}C${P(len * .65, wid * .9)} ${P(len * .15, wid)} ${P(2, 0)}Z`;
    veins += `M${P(2, 0)}L${P(len - 1, 0)}`;
  }
  return { blade, veins };
}

/** @param {number} i 0..19 */
export function leafOf(i) {
  const bell = (/** @type {number} */ t, /** @type {number} */ m, /** @type {number} */ a, /** @type {number} */ b) => t < m ? Math.pow(Math.max(0, Math.sin(Math.PI / 2 * t / m)), a) : Math.pow(Math.max(0, Math.cos(Math.PI / 2 * (t - m) / (1 - m))), b);
  switch (i) {
    case 0: { // Ginkgo biloba: fan with a central notch and fine radiating veins
      const pts = [];
      for (let a = -56; a <= 56; a += 2) {
        const notch = 1 - .42 * Math.exp(-Math.pow(a / 7, 2)), edge = 1 - .12 * Math.pow(Math.abs(a) / 56, 6);
        const r = 25 * notch * edge, th = a * Math.PI / 180;
        pts.push(pt(17 + r * Math.cos(th), 24 + r * Math.sin(th)));
      }
      return { blade: "M17 24L" + pts.join("L") + "Z", veins: `M3 25Q9 24 17 24` + [-48, -34, -20, -8, 8, 20, 34, 48].map(a => `M17 24L${pt(17 + 22 * Math.cos(a * Math.PI / 180), 24 + 22 * Math.sin(a * Math.PI / 180))}`).join("") };
    }
    case 1: return palm([[-78, 18, 30], [-38, 22, 26], [0, 29, 28], [38, 22, 26], [78, 18, 30]], 11, { teeth: 0 }); // Acer platanoides
    case 2: return palm([[-96, 15, 22], [-64, 22, 18], [-32, 27, 16], [0, 31, 16], [32, 27, 16], [64, 22, 18], [96, 15, 22]], 8, { sweep: 110 }); // Acer palmatum
    case 3: return lobed(4, t => 18 * bell(t, .62, .7, .8), .45, false); // Quercus robur
    case 4: return lobed(4, t => 19 * bell(t, .55, .6, .9), .3, true); // Quercus rubra
    case 5: return simple(16, 68, t => 17 * Math.pow(Math.sin(Math.PI * Math.pow(t, .78)), .85) * (1 + .03 * Math.sin(t * 60)), { veins: 7 }); // Fagus sylvatica
    case 6: return simple(16, 68, t => 20 * bell(t, .28, .8, 1.7), { teeth: 14, amp: .1, veins: 6 }); // Betula pendula
    case 7: return simple(16, 64, t => 21 * Math.pow(Math.sin(Math.PI * Math.pow(t, .8)), .6), { teeth: 7, amp: .07, veins: 5 }); // Populus tremula
    case 8: return palm([[-62, 19, 24], [-30, 25, 22], [0, 28, 20], [30, 25, 22], [62, 19, 24]], 8.5, { teeth: 20 }); // Liquidambar
    case 9: return palm([[-62, 21, 30], [-31, 26, 28], [0, 29, 28], [31, 26, 28], [62, 21, 30]], 15.5, { sweep: 104, round: .8 }); // Platanus x hispanica
    case 10: { // Tilia cordata: heart-shaped base, short point
      const o = simple(18, 68, t => 22 * bell(t, .3, .6, 1.3), { teeth: 20, amp: .06, veins: 5, notch: 4 });
      return o;
    }
    case 11: return simple(18, 68, t => 17 * bell(t, .62, .5, .7), { teeth: 18, amp: .13, top: .72, veins: 8 }); // Ulmus minor (smaller lower?) asymmetric
    case 12: return simple(14, 70, t => 11.5 * Math.pow(Math.sin(Math.PI * Math.pow(t, .8)), .75), { teeth: 15, amp: .3, veins: 9 }); // Castanea sativa
    case 13: return simple(14, 70, t => 6.5 * bell(t, .48, .8, .9), { veins: 5 }); // Salix alba
    case 14: return simple(16, 68, t => 7.5 * bell(t, .5, .75, .75), { veins: 0 }); // Olea europaea
    case 15: // Liriodendron tulipifera: two basal and two apical lobes, flat notched tip
      return { blade: "M16 24L19 14L24 5L33 13L37 17L50 9L57 6L62 13L58 24L62 35L57 42L50 39L37 31L33 35L24 43L19 34Z", veins: "M3 25Q9 24 16 24H58M16 24L24 8M16 24L24 40M37 24L55 10M37 24L55 38" };
    case 16: return simple(16, 68, t => 15 * bell(t, .45, .6, 1), { teeth: 22, amp: .14, veins: 12 }); // Carpinus betulus
    case 17: return simple(18, 62, t => 22 * bell(t, .58, .55, .45), { teeth: 9, amp: .1, veins: 6, notch: 4 }); // Corylus avellana
    case 18: return leaflets([[-72, 22, 5], [-48, 29, 6.5], [-24, 34, 7.5], [0, 38, 8], [24, 34, 7.5], [48, 29, 6.5], [72, 22, 5]], 20); // Aesculus
    default: { // Sorbus aucuparia: pinnate, five pairs and a terminal leaflet
      const L = [[0, 15, 3.8, 36]];
      for (let k = 0; k < 5; k++) for (const sg of [-1, 1]) L.push([sg * 58, 15, 3.8, 4 + k * 7.5]);
      return leaflets(L, 17);
    }
  }
}
