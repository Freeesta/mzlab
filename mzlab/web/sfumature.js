// @ts-check
"use strict";
// Shades of one file colour for the precursors of an MS2 file (shadeOf, precShade): one precursor is drawn in the file colour, several in shades of it that keep
// its hue, the same in the precursor rows of the file list, the precursor chromatogram and the split spectrum. Classic script loaded right after explore.js (isDark).
// the shades of ONE file colour, for the precursors of an MS2 file: shade 0 is the file colour itself, the others step its OKLab lightness (darker first on a light page,
// lighter first on a dark one) with the hue kept, as far apart as the range of a readable line allows (never under 0.05); chroma is cut only to stay inside sRGB
const shadeOf = (() => {
  const memoS = /** @type {Map<string, string>} */ (new Map()), cb = Math.cbrt;
  const lin = (/** @type {number} */ v) => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  const gam = (/** @type {number} */ v) => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
  const toLab = (/** @type {string} */ h) => {
    if (!/^#[0-9a-f]{6}$/i.test(h)) return null;
    const [r, g, b] = [1, 3, 5].map(k => lin(parseInt(h.slice(k, k + 2), 16)));
    const l = cb(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b), m = cb(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b), s = cb(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    return [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s];
  };
  const toRgb = (/** @type {number} */ L, /** @type {number} */ a, /** @type {number} */ b) => {
    const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3;
    return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s];
  };
  const hex = (/** @type {number} */ L, /** @type {number} */ a, /** @type {number} */ b) => {
    let k = 1, lo = 0, hi = 1; const ok = (/** @type {number} */ f) => toRgb(L, a * f, b * f).every(v => v >= -1e-4 && v <= 1 + 1e-4);
    if (!ok(1)) { for (let j = 0; j < 14; j++) { k = (lo + hi) / 2; if (ok(k)) lo = k; else hi = k; } k = lo; }
    return "#" + toRgb(L, a * k, b * k).map(v => Math.round(Math.min(255, Math.max(0, gam(Math.min(1, Math.max(0, v)))))).toString(16).padStart(2, "0")).join("");
  };
  return (/** @type {string} */ c, /** @type {number} */ i, /** @type {number} */ n) => {
    if (!(n > 1) || !(i > 0)) return c;
    const dark = isDark(), key = `${c}|${i}|${n}|${dark ? 1 : 0}`, got = memoS.get(key); if (got) return got;
    const lab = toLab(c); if (!lab) return c;
    const [lo, hi] = dark ? [0.45, 0.93] : [0.28, 0.82], sides = dark ? [1, -1] : [-1, 1];
    /** @type {number[]} */ let ls = [];
    for (let st = 0.14; ; st *= 0.85) {
      ls = []; for (let k = 1; k < 40 && ls.length < n - 1; k++) for (const sd of sides) { const L = lab[0] + sd * k * st; if (L >= lo && L <= hi && ls.length < n - 1) ls.push(L); }
      if (ls.length >= n - 1 || st < 0.06) break;
    }
    const out = ls.length ? hex(ls[(i - 1) % ls.length], lab[1], lab[2]) : c; memoS.set(key, out); return out;
  };
})();
/** the colour of the precursor `prec` of an MS2 file: the file colour when the file has one precursor, else its shade by the place of the precursor (sorted m/z);
 *  a file of more than 12 precursors (DDA) keeps the file colour: shades that close could not be told apart @param {Bag | null | undefined} f @param {unknown} prec */
const precShade = (f, prec) => {
  if (!f) return "";
  const set = [...new Set(/** @type {number[]} */ (f.precursors || []))].sort((a, b) => a - b), q = Number(String(prec ?? "").split("~")[0]), i = prec == null || prec === "" || !isFinite(q) ? -1 : set.findIndex(v => Math.abs(v - q) < 0.6);
  return set.length > 12 || i < 0 ? f.color : shadeOf(f.color, i, set.length);
};
