// @ts-nocheck
// The noise region of an integration (the stretch S/N is measured on): what it holds, shown on the chart and after a pick. The estimator is the engine's
// (peakq_lr::noise_sd: SD, n - 1, around the straight line fitted in the stretch, at least 5 scans); this only counts and warns, it never changes an area.
// A new pick belongs to its own record (`it.nz = { z, scope: "file" }`); the legacy pick of a trace (`p.noise[ion]`) keeps working, and «every file of the
// trace» is a menu entry. Classic script, loaded by grafici.js (drawing a zone) and eventi.js (a pick) on first use.
const nzT = (k, p) => I18N.t(k, p);
const NZ_MIN_SCANS = 5;          // as noise_sd
const nzFmt = (v) => (Math.abs(v) >= 1e4 || (v !== 0 && Math.abs(v) < 0.01) ? v.toExponential(2) : String(+v.toPrecision(3)));

/** Facts about the stretch [z0, z1] (min) of a trace: usable scans, SD about the fitted line, and what makes it a poor noise region. Pure. */
function nzDescribe(x, y, z) {
  const lo = Math.min(z[0], z[1]), hi = Math.max(z[0], z[1]), px = [], py = [];
  let bad = 0;
  for (let i = 0; i < x.length && i < y.length; i++) {
    if (!(x[i] >= lo && x[i] <= hi)) continue;
    if (Number.isFinite(x[i]) && Number.isFinite(y[i])) { px.push(x[i]); py.push(y[i]); } else bad++;
  }
  const n = px.length, out = { lo, hi, n, sd: null, state: "ok", warn: [] };
  if (bad) { out.state = "nonfinite"; out.warn.push("noise.w.nonfinite"); return out; }
  if (n < NZ_MIN_SCANS) { out.state = "few"; out.warn.push("noise.w.few"); return out; }
  const mx = px.reduce((a, b) => a + b, 0) / n, my = py.reduce((a, b) => a + b, 0) / n;
  let sxx = 0, sxy = 0; for (let i = 0; i < n; i++) { sxx += (px[i] - mx) ** 2; sxy += (px[i] - mx) * (py[i] - my); }
  const k = sxx > 0 ? sxy / sxx : 0, res = py.map((v, i) => v - (my + k * (px[i] - mx)));
  if (py.every(v => v === py[0])) { out.state = "flat"; out.warn.push("noise.w.flat"); return out; }     // constant: the engine gives no S/N
  const sd = Math.sqrt(res.reduce((a, r) => a + r * r, 0) / (n - 1));
  out.sd = sd;
  const ar = res.map(Math.abs).sort((a, b) => a - b), mad = 1.4826 * ar[Math.floor(n / 2)];
  if (mad > 0 && ar[n - 1] > 6 * mad) out.warn.push("noise.w.spike");          // one point far outside the rest: a peak or a spike inside the region
  const dt = []; for (let i = 1; i < n; i++) dt.push(px[i] - px[i - 1]); dt.sort((a, b) => a - b);
  if (dt[dt.length - 1] > 3 * dt[Math.floor(dt.length / 2)]) out.warn.push("noise.w.gaps");   // a hole in the scans
  return out;
}

const nzUnit = (p) => (p.kind === "pda" ? "mAU" : "counts");
const nzScope = (p, it) => (it.nz ? it.nz.scope : p.noise && p.noise[it.ion] ? "trace" : "file");
const nzScopeText = (p, it) => (nzScope(p, it) === "trace" ? nzT("noise.scope.trace") : nzT("noise.scope.file"));
const nzZone = (p, it) => (it.nz && it.nz.z) || (p.noise && p.noise[it.ion]) || it.noise || null;

/** One line: interval, scans, estimator, units, scope. */
function nzLine(p, s, it) {
  const z = nzZone(p, it); if (!z) return "";
  const d = nzDescribe(s.x, s.y, z);
  const head = nzT("noise.line", { a: nzFmt(d.lo), b: nzFmt(d.hi), n: d.n, scope: nzScopeText(p, it) });
  const val = d.sd == null ? nzT("noise.undef") : nzT("noise.sd", { v: nzFmt(d.sd), u: nzUnit(p) });
  return [head, val, ...d.warn.map(w => nzT(w, { min: NZ_MIN_SCANS }))].join(" · ");
}

/** The text on the shaded band (bottom, small); the warning shows in the mark so it is never colour alone. */
function nzPaint(g, p, s, it, xa, xb, yb) {
  const d = nzDescribe(s.x, s.y, nzZone(p, it)), txt = (d.warn.length ? "⚠ " : "") + nzLine(p, s, it);
  g.save(); g.font = "11px system-ui"; g.fillStyle = ecss("--ink"); g.textBaseline = "bottom";
  g.beginPath(); g.rect(xa, yb - 16, Math.max(0, xb - xa), 16); g.clip(); g.fillText(txt, xa + 3, yb - 3); g.restore();
}

/** A pick: the region belongs to this record only; says what it holds. */
function nzPick(p, it, z, s) {
  it.nz = { z, scope: "file" };
  const m = s ? nzLine(p, s, it) : "";
  if (m) nearMsg(m);
}

/** «Every file of this trace»: the legacy trace scope (p.noise[ion]), the records of the trace follow it. */
function nzToTrace(p, it) {
  const z = nzZone(p, it); if (!z) return;
  pushIh(p, intSnap(p));
  p.noise = { ...(p.noise || {}), [it.ion]: z };
  p.ints.forEach(i => { if (i.ion === it.ion) delete i.nz; });
  draw(p); uiSave(); window.MANINT?.sync();
}

window.NOISEINFO = { describe: nzDescribe, line: nzLine, paint: nzPaint, pick: nzPick, toTrace: nzToTrace, zoneOf: nzZone };

// the entry of the context menu of a chromatogram: shown on a window that has a region of its own
if (typeof AZIONI !== "undefined") AZIONI.register({ id: "chrom.noise", group: "tools", order: 2, views: ["chrom", "xic", "mrm"],
  rows: (c) => { const it = c.p.ints && c.p.ints.find(i => c.x >= Math.min(i.a, i.b) && c.x <= Math.max(i.a, i.b));
    return it && it.nz ? [{ name: nzT("int.menu.noiseTrace"), icon: null, run: () => nzToTrace(c.p, it) }] : []; } });
