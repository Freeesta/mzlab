// Jaggedness of the drawn smoothed line (sign changes of the vertical step between neighbouring vertices) against the raw line of the same synthetic noisy trace; prints one JSON object. See tests/test_smooth_line.py.
import { smoothLine, rawLine } from "../mzlab/web/decima.js";

let seed = 7;
const rnd = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };
// the 1-2-1 filter of shell.js: one pass, whatever the k that grafici.js passes
const s121 = y => { const n = y.length, o = new Array(n); for (let i = 0; i < n; i++) { const v = y[i], a = i ? y[i - 1] : v, c = i < n - 1 ? y[i + 1] : v; o[i] = (a + 2 * v + c) / 4; } return o; };
const smooth = s121;
const flips = v => { let n = 0, prev = 0; for (let k = 3; k < v.length; k += 2) { const d = Math.sign(v[k] - v[k - 2]); if (d && prev && d !== prev) n++; if (d) prev = d; } return n; };
const xs = v => { for (let k = 2; k < v.length; k += 2) if (v[k] < v[k - 2]) return false; return true; };

const out = [];
for (const [n, cols] of [[400, 800], [1200, 800], [3000, 800], [50000, 800], [200000, 1400]]) {
  const x = Array.from({ length: n }, (_, i) => 20 * i / (n - 1));
  const y = x.map(t => 1000 + 300 * rnd() + [4, 9, 13, 18].reduce((s, c) => s + 2e5 * Math.exp(-0.5 * ((t - c) / 0.08) ** 2), 0));
  const X = t => t / 20 * cols, V = v => 400 - v / 600;
  const raw = rawLine(x, y, 0, 20, X, V).v, sm = smoothLine(x, smooth(y), 0, 20, X, V);
  out.push({ n, cols, raw: flips(raw), smooth: flips(sm.v), monotoneX: xs(sm.v), pts: sm.v.length / 2, thin: sm.thin });
}
// a one-column negative dip between zeros (background-corrected trace) must survive the dense reduction
{ const n = 4000, x = Array.from({ length: n }, (_, i) => i / (n - 1)), y = x.map((_, i) => (i === 2000 ? -500 : 0));
  const d = smoothLine(x, y, 0, 1, t => t * 100, v => 50 - v / 10).v; const lg = smoothLine(x, y.map((v, i) => (i === 2000 ? -200 : i === 2001 ? 20 : 0)), 0, 1, t => t * 100, v => 50 - v / 10, 1.5, false).v;
  out.push({ dip: Math.max(...d.filter((_, k) => k % 2)), logPeak: Math.min(...lg.filter((_, k) => k % 2)) }); }
console.log(JSON.stringify(out));
