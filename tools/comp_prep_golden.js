// Golden of the composition spectrum preparation: the JavaScript the panel ran before it moved to Rust (copied from composizione.js at
// origin/main fef1f149), applied to a synthetic profile spectrum with an isotope pattern and noise.
//   node tools/comp_prep_golden.js > tests/golden/ref/composition_prep.json
"use strict";
const numIt = v => parseFloat(String(v).replace(",", "."));
const median = a => { const s = a.slice().sort((x, y) => x - y), n = s.length; return n ? (n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2) : 0; };
function observed(mz, d, tolDa = 0.006) {
  if (!d || !d.mz) return { m1: null, m2: null };
  const at = t => { let best = 0; d.mz.forEach((m, i) => { if (Math.abs(m - t) <= tolDa && d.y[i] > best) best = d.y[i]; }); return best; };
  const i0 = at(mz); if (!i0) return { m1: null, m2: null };
  const a = at(mz + 1.0033548), b = at(mz + 2.0067096);
  return { m1: a ? a / i0 : null, m2: b ? b / i0 : null };
}
function obsText(mz, d) {
  if (!d || !d.mz || mz == null) return "";
  const out = []; d.mz.forEach((m, i) => { if (m >= mz - 0.5 && m <= mz + 6.5 && d.y[i] > 0) out.push(`${m.toFixed(5)}:${d.y[i].toPrecision(6)}`); });
  return out.join(";");
}
function centroidMax(d) {
  const mz = [], y = [];
  for (let i = 0; i < d.mz.length; i++) {
    const a = d.y[i - 1], b = d.y[i], c = d.y[i + 1];
    if (i > 0 && i < d.mz.length - 1 && b > a && b >= c) {
      const den = a - 2 * b + c, sh = den ? 0.5 * (a - c) / den : 0, step = sh >= 0 ? d.mz[i + 1] - d.mz[i] : d.mz[i] - d.mz[i - 1];
      mz.push(d.mz[i] + sh * step); y.push(b - 0.25 * (a - c) * sh);
    } else if ((i === 0 || i === d.mz.length - 1) && b > 0 && (i === 0 ? b >= c : b > a)) { mz.push(d.mz[i]); y.push(b); }
  }
  return { mz, y };
}
const snKeep = (d, sn) => { if (!(sn > 0) || !d || !d.y || !d.y.length) return d; const lim = sn * median(d.y.filter(v => v > 0)), mz = [], y = []; d.mz.forEach((m, i) => { if (d.y[i] >= lim) { mz.push(m); y.push(d.y[i]); } }); return { mz, y }; };
const prepSpec = (d, s) => { if (!d || !d.mz) return d; let x = d; if (s && s.cent === "max") x = centroidMax(x); return snKeep(x, s && s.sn); };
const peaksOf = t => { const mz = [], y = []; String(t || "").split(/\n/).forEach(l => { const a = l.trim().split(/[\s;,:\t]+/).map(x => numIt(x)); if (a.length >= 2 && a[0] > 0 && a[1] > 0) { mz.push(a[0]); y.push(a[1]); } }); return { mz, y }; };
function scoreParams(q, d, ms2, s) {
  s = s || {};
  const sint = (s.sint ?? 30) / 100, ms = ms2 ? snKeep(peaksOf(ms2), s.sn) : null;
  Object.assign(q, { r200: s.r200 ?? 70000, sppm: s.sppm ?? 3, sint, isotol: sint, imin: s.ithr ?? 0.1, inoise: s.ithr ?? 0.1, fppm: s.ftol || "", norm: s.norm && s.norm !== "fit" ? s.norm : "",
    w: [s.w0 ?? 1, s.w1 ?? 2, s.w2 ?? 1].join(","), obs: d && q.mz != null ? obsText(q.mz, d) : "", frags: ms ? ms.mz.map((m, i) => `${m}:${ms.y[i]}`).join(";") : "" });
  if (!q.obs && !q.frags) delete q.w;
  return q;
}
const qs = q => Object.entries(q).filter(([, v]) => v != null && v !== "").map(([k, v]) => `${k}=${encodeURIComponent(v)}`).join("&");

// synthetic profile: C20H25N3O [M+H]+ (324.20704) with M+1 and M+2 at 23.2 % and 2.6 %, Gaussian peaks (FWHM 0.01), noise from a fixed generator
let seed = 12345; const rnd = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
const MZ = 324.20704, pats = [[0, 1e6], [1.003355, 2.32e5], [2.00671, 2.6e4]];
const mz = [], y = [];
for (let m = MZ - 1; m < MZ + 4; m += 0.002) { let v = 5 + 45 * rnd(); for (const [o, h] of pats) v += h * Math.exp(-0.5 * ((m - MZ - o) / (0.01 / 2.3548)) ** 2); mz.push(+m.toFixed(5)); y.push(+v.toPrecision(7)); }
const ms2 = "";  // fragments are exercised by a second case below
const FR = "306.19648 4.2e5\n279.18597 1.1e5\n 91.0542 3.0e3\n 77.0386 8.0e2\n 55.0178 2.0e1";
const spec = mz.map((m, i) => `${m}\t${y[i]}`).join("\n");
const base = { mz: MZ, ion: "[M+H]+", tol: 5, unit: "ppm", max: 10, n: "none", rdb: "-1,100", elements: "C:0-30,H:0-60,N:0-6,O:0-6", rules: "" };
const cases = [{ name: "max_sn", s: { cent: "max", sn: 3, minfit: 0 }, ms2: "" }, { name: "max_sn_minfit", s: { cent: "max", sn: 3, minfit: 50 }, ms2: FR },
  { name: "file_nosn", s: { cent: "file", sn: 0, minfit: 0 }, ms2: "" }].map(c => {
  const d = { mz, y }, s = { ...c.s }, p = prepSpec(d, s), raw = observed(MZ, d), cen = observed(MZ, p);
  const q = scoreParams({ ...base }, p, c.ms2, s);
  return { name: c.name, params: c.s, ms2: c.ms2, old_query: qs(q), old_observed_raw: raw, old_observed_prepared: cen, n_prepared: p.mz.length };
});
process.stdout.write(JSON.stringify({ mz: MZ, base: qs(base), spec, cases }) + "\n");
