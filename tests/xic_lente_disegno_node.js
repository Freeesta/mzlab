// Node check of XICDRAW.ticks / columns (mzlab/web/xic-lente-disegno.js): round, equidistant, equally-decimal ticks. Exits 1 on the first failure.
const fs = require("fs"), assert = require("assert");
const D = new Function(fs.readFileSync(process.argv[2], "utf8").replace("const XICPIECES", "var XICPIECES").replace("const XICDRAW", "var XICDRAW") + ";return XICDRAW")();
const show = (a, b) => { const t = D.ticks(a, b); return t.vals.map(v => v.toFixed(t.dec)); };
assert.deepStrictEqual(show(0.5, 20), ["5", "10", "15", "20"]);
assert.deepStrictEqual(show(0, 20), ["0", "5", "10", "15", "20"]);
assert.deepStrictEqual(show(0, 18), ["0", "5", "10", "15"]);
assert.deepStrictEqual(show(0.5, 10.3), ["2", "4", "6", "8", "10"]);
assert.deepStrictEqual(show(12, 14), ["12.0", "12.5", "13.0", "13.5", "14.0"]);   // zoom on 2 min: one decimal on every tick
assert.deepStrictEqual(show(14.2, 14.5), ["14.2", "14.3", "14.4", "14.5"]);
for (const [a, b] of [[0, 20], [0.5, 10.3], [3, 47], [0, 120], [13.7, 14.1], [0, 1], [5, 5.04]]) {
  const t = D.ticks(a, b), d = t.vals.map((v, i) => i ? v - t.vals[i - 1] : 0).slice(1);
  assert(t.vals.length >= 4 && t.vals.length <= 10, [a, b, t.vals]);
  assert(d.every(x => Math.abs(x - d[0]) < 1e-9), ["equidistant", a, b, t.vals]);
  assert(t.vals.every(v => v >= a - 1e-9 && v <= b + 1e-9), ["inside", a, b, t.vals]);
}
// a 0.05 min peak on 20 min at 160 px is one column wide and keeps its top
const n = 4000, rt = Array.from({ length: n }, (_, i) => 20 * i / (n - 1)), y = rt.map(r => Math.exp(-(((r - 14.3) / 0.015) ** 2) / 2) * 1000 + 1);
const idx = D.columns({ rt, y }, 160), top = Math.max(...idx.map(i => y[i]));
assert(top > 990, top); assert(idx.length <= 4 * 160, idx.length);
// the shared pieces used by the map XIC: axis numbers stay inside [lo, hi]; trace is a line unless asked to fill, and keeps the tall column
const calls = [], g = { globalAlpha: 1, measureText: s => ({ width: 6 * s.length }), beginPath() {}, moveTo() {}, lineTo() {}, stroke() {}, closePath() {}, setLineDash() {}, fill() { calls.push(["fill", this.fillStyle, this.globalAlpha]); }, fillText(s, x) { calls.push(["text", s, x]); } };
const X = v => 6 + v / 20 * 150, tx = D.axis(g, X, 0, 20, { base: 80, labelY: 94, lo: 1, hi: 159, color: "#123", font: "9px sans-serif" });
assert.strictEqual(tx.length, 5); assert(calls.filter(c => c[0] === "text").every(c => c[2] >= 1 && c[2] <= 159));
calls.length = 0; D.trace(g, { rt, y }, X, v => 80 - v / 1000 * 60, 80, 150, "#e69f00");
assert(!calls.some(c => c[0] === "fill"), calls);
D.trace(g, { rt, y }, X, v => 80 - v / 1000 * 60, 80, 150, "#e69f00", undefined, true);
assert.deepStrictEqual(calls.pop(), ["fill", "#e69f00", 0.3]);
// candidates (#4766): only a supported peak is filled, down to its own baseline; a spike outside every candidate gets no fill and no label
{ const f = [], pts = [], gg = { globalAlpha: 1, lineWidth: 1, beginPath() {}, closePath() {}, stroke() {}, moveTo(x, yy) { pts.push(yy); }, lineTo(x, yy) { pts.push(yy); }, fill() { f.push(this.fillStyle); } };
  const tr = { rt: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9], y: [10, 10, 900, 10, 10, 40, 80, 40, 10, 10] };
  const c = { apex: 6, from: 4, to: 8, base: [10, 10], height: 70, sn: 12, scans: 3, points: 5 };
  pts.length = 0; const drawn = D.cands(gg, tr, [c], v => v, v => 100 - v / 10, "#c00");
  assert.deepStrictEqual(f, ["#c00"]); assert.strictEqual(drawn.length, 1);
  assert(Math.min(...pts) >= 100 - 80 / 10 - 1e-9, pts);                 // never up to the spike at 900
  assert.strictEqual(D.labelled([c], 1.5), c);                           // cursor on background: the tallest candidate keeps its label
  assert.strictEqual(D.under([c], 1.5), null);                           // ...but no candidate is "under" it
  assert.strictEqual(D.under([c], 6.2), c);
  assert.strictEqual(D.labelled([], 2), null); assert.strictEqual(D.labelled(null, 2), null);
  const c2 = { ...c, apex: 1, from: 0, to: 2, height: 500 };
  assert.strictEqual(D.labelled([c, c2], 6), c); assert.strictEqual(D.labelled([c, c2], 9.5), c2); }
// the lens window: a 0.05 min peak on a 20 min run gets at least 1 min around the apex; a flat or short trace gets none (the whole run)
{ const b = y.indexOf(Math.max(...y)), w = D.peakWindow({ rt, y }, b);
  assert(w && w[1] - w[0] >= 1 - 1e-9 && w[1] - w[0] < 2 && w[0] < 14.3 && w[1] > 14.3, w);
  assert.strictEqual(D.peakWindow({ rt: [0, 1, 2], y: [1, 5, 1] }, 1), null);
  const v = D.slice({ rt, y }, w[0], w[1]); assert(v.rt.length > 50 && v.rt.length < 600, v.rt.length); }

// the scan marker stays inside the window: a scan far from the apex widens it (background or a second peak stays comparable); a scan inside changes nothing
{ const b = y.indexOf(Math.max(...y)), w0 = D.peakWindow({ rt, y }, b), w1 = D.peakWindow({ rt, y }, b, rt[b] + 0.1), w2 = D.peakWindow({ rt, y }, b, rt[b] - 3);
  assert.deepStrictEqual(w1, w0); assert(w2 && w2[0] <= rt[b] - 3 && w2[1] >= rt[b], w2); }
{ // Max sits on the title row (a second row ran into the apex label) and the ion is cut first, before the corner button
  const txt = [], mk = () => ({ font: "", measureText: s => ({ width: 6 * s.length }), clearRect() {}, beginPath() {}, moveTo() {}, lineTo() {}, stroke() {}, closePath() {}, fill() {}, save() {}, restore() {}, setLineDash() {}, fillText(s, x, y) { txt.push([s, x, y]); } });
  const tr = { rt: [0, 1, 2, 3, 4], y: [0, 2, 8400000, 3, 0] }, look = { line: "l", ink: "i", muted: "m", accent: "a", max: "Max" };
  D.draw(mk(), 220, 120, tr, { ...look, title: "m/z 228.8–229.3" });
  const nl = txt.find(c => c[0].includes("Max 8.4E6")), ti = txt.find(c => c[0].startsWith("m/z"));
  assert(nl && ti && nl[2] === ti[2] && nl[1] > ti[1], txt); assert(nl[1] + 6 * nl[0].length <= 220 - 20, nl);
  txt.length = 0; D.draw(mk(), 200, 120, tr, { ...look, title: "m/z 228.8\u2013229.3 \u00b7 a very long file name" });
  const n2 = txt.find(c => c[0].includes("Max 8.4E6")), t2 = txt.find(c => c[0].startsWith("m/z"));
  assert(n2 && t2 && t2[0].endsWith("\u2026") && t2[0].length >= 16, txt); assert(n2[1] + 6 * n2[0].length <= 200 - 20, n2);
  txt.length = 0; D.draw(mk(), 110, 120, tr, { ...look, title: "m/z 228.8\u2013229.3" });
  assert(!txt.some(c => c[0].includes("Max")) && txt.some(c => c[0].startsWith("m/z 228")), txt);
  // no candidates: no apex label (a tiny autoscaled XIC with a spike draws a plain line); a pinned note sits in the top margin, above the plot
  txt.length = 0; let r = D.draw(mk(), 220, 120, tr, { ...look, title: "m/z 1", label: true, cands: [], note: "No supported peak at this scan" });
  assert(!txt.some(c => /^\d+\.\d$/.test(c[0])), txt); assert.strictEqual(r.pick, null);
  const nt = txt.find(c => c[0].startsWith("No supported")); assert(nt && nt[2] < r.y0, [nt, r.y0]);
  txt.length = 0; r = D.draw(mk(), 220, 120, tr, { ...look, title: "m/z 1", label: true, cands: [{ apex: 2, from: 1, to: 3, base: [1, 1], height: 8399999, sn: 40, scans: 2, points: 3 }] });
  assert(txt.some(c => c[0] === "2.0"), txt); assert(r.pick && r.pick.apex === 2); }
console.log("ok");
