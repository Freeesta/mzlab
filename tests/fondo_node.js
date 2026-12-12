// Node check of FONDO (mzlab/web/fondo.js: panel state, migration, initial zone) and of the automatic spectrum background windows (fondo-spettro.js). Exits 1 on the first failure.
const fs = require("fs"), assert = require("assert");
const NUM = fs.readFileSync(require("path").resolve(__dirname, "../mzlab/web/numeri.js"), "utf8");   // maxOf / minOf: the page loads numeri.js before fondo.js
const FONDO = new Function(NUM + ";" + fs.readFileSync(process.argv[2], "utf8").replace("const FONDO", "var FONDO") + ";return FONDO")();
const FONDOSP = new Function("FONDO", "COMMANDS", fs.readFileSync(process.argv[3], "utf8").replace("const FONDOSP", "var FONDOSP") + ";return FONDOSP")(FONDO, { handler() {}, run: (_id, _p, fn) => fn() });
let seed = 12345; const rnd = () => { seed |= 0; seed = (seed + 0x6D2B79F5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const gauss = () => Math.sqrt(-2 * Math.log(rnd() + 1e-12)) * Math.cos(2 * Math.PI * rnd());
const N = 3000, x = Array.from({ length: N }, (_, i) => i * 0.01), sd = 1000;
const noise = () => x.map(() => 5000 + sd * gauss());
const mean = a => a.reduce((p, q) => p + q, 0) / a.length;
const peak = (h, c, fwhm) => x.map(t => h * Math.exp(-4 * Math.log(2) * Math.pow((t - c) / fwhm, 2)));
// 5. the migration of an old notebook
{
  assert.deepStrictEqual(FONDO.migra({ snip: true, snipw: 2 }), { mode: "auto", w: 2, ib: null });
  assert.deepStrictEqual(FONDO.migra({ ibk: { mode: "line", a: [0, 1], b: [5, 6], clip: true } }), { mode: "tract", w: 1, ib: { mode: "line", a: [0, 1], b: [5, 6] } });
  assert.strictEqual(FONDO.clipOld({ ibk: { mode: "mean", a: [0, 1], clip: true } }), true);
  assert.strictEqual(FONDO.clipOld({ fondo: { mode: "none" }, ibk: { clip: true } }), false);
  assert.deepStrictEqual(FONDO.migra({}), { mode: "none", w: 1, ib: null });
  assert.deepStrictEqual(FONDO.migra({ fondo: { mode: "auto", w: 0.5 } }), { mode: "auto", w: 0.5, ib: null });
}
// 6. the initial zone and the saved state (the arithmetic itself is in Rust: crates/mzlab-core/tests/trace_fondo_*.rs)
{
  assert.strictEqual(FONDO.zoneEnd(x, { mode: "auto" }), 0.5);
  assert.strictEqual(FONDO.zoneEnd(x, { mode: "auto", zd: 1.2 }), 1.2);
  assert.strictEqual(FONDO.zoneEnd(x, { mode: "none" }), -Infinity);
  assert.deepStrictEqual(FONDO.migra({ fondo: { mode: "auto", w: 1, zd: 0.8 } }), { mode: "auto", w: 1, ib: null, zd: 0.8 });
}
seed = 777;   // the draws of the sections that moved to Rust no longer come before this trace
// 8. automatic background windows for the spectrum: waste (zeros) + solvent front + stable state + gradient with a peak; the best window is quiet, after the front, and holds no peak
{
  const fr = peak(5e6, 2.0, 0.3), pk = peak(2e5, 6, 0.2), y = noise().map((v, i) => x[i] < 1.5 ? 0 : v + fr[i] + pk[i] + (x[i] > 10 ? (x[i] - 10) * 4000 : 0)), r = FONDOSP.regioni(x, y, 2.6);   // the end of the front is the engine's (QUALITA.fondoFront); here its place for this synthetic front
  assert(r && r.lead > 2 && r.lead < 3.5, "lead " + (r && r.lead));
  assert(r.cands.length === 3 && r.cands.every(c => c[0] >= r.lead && c[1] > c[0]), JSON.stringify(r));
  assert(r.cands[0][1] < 10 && !(r.cands[0][0] <= 6 && r.cands[0][1] >= 6), "best " + r.cands[0]);
  const ov = (a, b) => a[0] < b[1] && b[0] < a[1]; assert(!ov(r.cands[0], r.cands[1]) && !ov(r.cands[1], r.cands[2]) && !ov(r.cands[0], r.cands[2]), "overlap");
  assert(FONDOSP.waste(x, y) >= 1.4 && FONDOSP.waste(x, noise()) === 0, "waste");
  assert.strictEqual(FONDOSP.regioni([0, 1, 2], [1, 1, 1], null), null);
}
// 9. background stretches proposed around a dragged peak range (chromatogram entry «Spectrum minus background»): as wide as the peak, half a width away, never before 0
{
  assert.deepStrictEqual(FONDOSP.around(5, 5.2), [4.7, 4.9, 5.3, 5.5]);
  assert.deepStrictEqual(FONDOSP.around(0.1, 0.5), [0, 0, 0.7, 1.1]);
}
console.log("ok");
