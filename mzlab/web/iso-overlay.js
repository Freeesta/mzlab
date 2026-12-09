// @ts-check
"use strict";
// The theoretical isotope pattern of a formula over the measured spectrum of a panel (p.iso), at unit and at high resolution alike. The comparison is the
// engine's (`iso-fit/1`: the library .wasm on the site, the `isofit` op in the app): this file asks it and draws the answer (sticks at their own m/z, the
// differences per stick, the unexplained peaks, the window to zoom on, the score). No pairing, scale or shift is computed here.
// Loaded on first use (picchi.js, spettro.js, banco.js); window.ISOOVER.
const ISOOVER = (() => {
  const T = (/** @type {string} */ k, /** @type {any} */ o) => I18N.t(k, o);
  const APP = /Windows/.test(navigator.userAgent) ? "http://mzlab.localhost/" : "mzlab://localhost/", redraw = /** @type {(p: any) => any} */ (/** @type {unknown} */ (draw));
  /** The `iso-fit/1` document of one request. @param {string} request */
  async function engine(request) {
    if (/** @type {any} */ (window).MZLAB_DESKTOP) {
      const r = await fetch(APP + "rpc", { method: "POST", body: JSON.stringify({ op: "isofit", request }) }), x = await r.text();
      if (r.status !== 200) { let j = null; try { j = JSON.parse(x); } catch (_) { /* plain text */ } throw j ? I18N.err(j) : new Error(x); }
      return JSON.parse(x);
    }
    return JSON.parse((await LIB.call("isofit", { request })).text);
  }
  /** The request members that are not the ion or the points: at high resolution the tolerance of the file's profile and the peak width of the simulation. */
  function params(/** @type {any} */ iso, /** @type {any} */ f, /** @type {number} */ level, /** @type {boolean} */ hrp) {
    /** @type {Record<string, any>} */ const o = {};
    if (hrp) {
      o.mode = "hr"; o.tol_ppm = HR.prof(f, level).tol;
      const k = HR.WDEF[iso.def || "fwhm"] || 1, R = iso.R === 0 ? 0 : (iso.R || (level > 1 ? f.res2 : f.res1) || 0);
      if (iso.fw && iso.fw.v > 0) o[iso.fw.mode === "ppm" ? "width_ppm" : "width_da"] = iso.fw.v / k; else if (R > 0) o.r200 = R;
    }
    if (iso.scale) o.scale = iso.scale;
    return o;
  }
  // first and last m/z an ion's answer looked at (it depends on the ion and the parameters only): the next requests carry just the points around it
  /** @type {Map<string, number[]>} */ const span = new Map();
  /** One answer per ion of the simulation (one adduct, or the adducts of the Bench form): [{ ad, fit }]. x = { f, d } of the spectrum drawn.
   *  @param {any} p @param {any} x @param {boolean} hrp */
  async function fits(p, x, hrp) {
    const iso = p.iso, d = x.d, par = params(iso, x.f, p.level, hrp), ads = iso.adds && iso.adds.length ? iso.adds.map((/** @type {any} */ a) => a.ad) : [iso.ad];
    const reqs = ads.map((/** @type {string} */ ad) => {
      const head = JSON.stringify({ formula: iso.formula, adduct: ad, ...par, ...(d.pmz ? { kind: "centroid" } : {}) }), w = span.get(head);
      const [a, b] = w ? spanOf(d.mz, w[0] - 2, w[1] + 2) : [0, d.mz.length];
      return { ad, head, text: `${head.slice(0, -1)},"mz":[${Array.prototype.slice.call(d.mz, a, b).join(",")}],"y":[${Array.prototype.slice.call(d.y, a, b).map((/** @type {number} */ v) => (v > 0 ? v : 0)).join(",")}]}` };
    });
    const key = reqs.map((/** @type {any} */ r) => r.text).join("\n");
    if (p._isoFit && p._isoFit.key === key) return p._isoFit.val;
    const val = [];
    for (const r of reqs) { const fit = await engine(r.text); span.set(r.head, [fit.window.mz0, fit.window.mz1]); val.push({ ad: r.ad, fit }); }
    p._isoFit = { key, val };
    return val;
  }
  /** Sets the pattern of a panel and zooms on the window the engine answers (one undo step); without a spectrum drawn yet, the pattern alone. @param {any} p @param {any} iso */
  async function set(p, iso) {
    if (!(p._a && p._a.data && p._a.data[0])) await redraw(p);
    const a = p._a, x = a && a.data && a.data[0];
    /** @type {number[] | null} */ let zoom = null;
    if (x && !iso.only) { const r = await fits({ iso, level: p.level }, x, !!a.hrp); zoom = r.reduce((/** @type {number[]} */ z, /** @type {any} */ q) => [Math.min(z[0], q.fit.window.mz0), Math.max(z[1], q.fit.window.mz1)], [Infinity, -Infinity]); }
    COMMANDS.run("spec.isotopes", p, () => { p.iso = iso; if (zoom) { p.zoom = zoom; p.zoomY = null; } });
    return redraw(p);
  }
  /** @type {Record<string, () => string>} */ const HOW = { fit: () => T("iso.fit.scale.fit"), mono: () => T("iso.fit.scale.mono"), window_top: () => T("iso.fit.scale.top") };
  const pc = (/** @type {number} */ v) => (v < 10 ? v.toFixed(1) : String(Math.round(v))) + "%";
  const sg = (/** @type {number} */ v, /** @type {number} */ n) => (v >= 0 ? "+" : "−") + Math.abs(v).toFixed(n);
  /** Paints the answers on the panel just drawn (p._a) and returns the legend entry. @param {any} p @param {CanvasRenderingContext2D} g @param {any[]} list */
  function paint(p, g, list) {
    const A = p._a, { X, Y, W, H } = A, f1 = fz(), col = ecss("--iso"), mirror = p.iso.view === "mirror", up = mirror ? -1 : 1;
    const inX = (/** @type {number} */ px) => px >= M.l && px <= W - M.r, cut = (/** @type {number} */ py) => Math.max(M.t, Math.min(H - M.b, py));
    // boxes already taken: the m/z labels of the measured peaks, then every label placed here
    /** @type {{ x: number, y: number, w: number, h: number }[]} */ const taken = (A.lbls || []).map((/** @type {any} */ b) => ({ x: b.x, y: b.y, w: b.w, h: b.h }));
    const hit = (/** @type {any} */ b) => taken.some(t => b.x < t.x + t.w && t.x < b.x + b.w && b.y < t.y + t.h && t.y < b.y + b.h);
    const lh = 13 * f1, bw = Math.max(5, 9 * f1), notes = [];
    A.isoLbls = [];                                     // the labels placed (text and box), for the tests and the tools that read the panel
    g.save(); g.lineWidth = 1.5;
    for (const { ad, fit } of list) {
      const k = fit.scale.factor, hr = fit.params.some((/** @type {any} */ q) => q.name === "mode" && q.value === "hr"), tag = list.length > 1 ? ad + " " : "";
      g.strokeStyle = g.fillStyle = ecss("--muted");
      for (const u of fit.unexplained) { const px = X(u.mz); if (!inX(px)) continue; g.beginPath(); g.arc(px, Y(0), 3, 0, 7); g.fillStyle = ecss("--panel"); g.fill(); g.stroke(); }      // quiet ring on the baseline: a peak of the cluster no stick explains
      g.strokeStyle = g.fillStyle = col;
      const fw = hr && p.iso.style === "profilo" ? HR.fwhmFn(p.iso, A.data[0].f, p.level) : null;
      if (fw && fit.sticks.length) {                                    // the Gaussian line of the simulation at its peak width, on the engine's scale
        const c = HR.isoCurve(fit.sticks.map((/** @type {any} */ s) => ({ mz: s.mz_theo, rel: s.rel_theo })), fw, p.iso.pts || 10); let on = false; g.beginPath();
        c.x.forEach((/** @type {number} */ m, /** @type {number} */ i) => { const px = X(m); if (!inX(px)) { on = false; return; } const py = cut(Y(up * k * c.y[i])); if (on) g.lineTo(px, py); else { g.moveTo(px, py); on = true; } }); g.stroke();
      }
      const order = [...fit.sticks].sort((a, b) => b.rel_theo - a.rel_theo);
      for (const s of order) {
        const px = X(s.mz_theo); if (!inX(px)) continue;
        const py = cut(Y(up * k * s.rel_theo)), y0 = cut(Y(0));
        // the stick at its own m/z, hollow: the measured peak under it stays in sight
        if (p.iso.mark === "marker") { g.setLineDash([3, 2]); g.beginPath(); g.moveTo(px, y0); g.lineTo(px, py); g.stroke(); g.setLineDash([]); g.beginPath(); g.arc(px, py, 3.5, 0, 7); g.stroke(); }
        else g.strokeRect(px - bw / 2, Math.min(py, y0), bw, Math.abs(y0 - py));
        if (s.rel_theo < 1) continue;
        const t = tag + (s.off ? "M+" + s.off : "M") + " " + pc(s.rel_theo) + " · " + (s.found ? pc(s.rel_obs) + " · Δ" + sg(s.d_rel, 1) + (hr ? " · " + sg(s.d_mz_ppm, 1) + " ppm" : "") : T("hr.iso.notFound"));
        g.font = fpx(11); const w = g.measureText(t).width;
        // beside the top of the stick, then one line further or nearer at a time (then on the other side) until it touches no other label
        /** @type {{ x: number, y: number, w: number, h: number } | null} */ let box = null;
        for (const side of [1, -1]) {
          const bx = side > 0 ? px + bw / 2 + 4 : px - bw / 2 - 4 - w; if (bx < M.l || bx + w > W - 2) continue;
          for (let i = 0; i < 16 && !box; i++) { const n = (i + 1 >> 1) * (i & 1 ? 1 : -1), by = mirror ? py + 3 + n * lh : py - lh - 1 - n * lh; if (by < 2 || by + lh > H - M.b - 1) continue; const b = { x: bx, y: by, w, h: lh }; if (!hit(b)) box = b; }
          if (box) break;
        }
        if (!box) continue;
        taken.push(box); A.isoLbls.push({ ...box, t, off: s.off, ad }); g.textAlign = "left";
        g.save(); g.lineJoin = "round"; g.lineWidth = 3; g.strokeStyle = ecss("--panel"); g.strokeText(t, box.x, box.y + lh - 3); g.restore();
        g.fillText(t, box.x, box.y + lh - 3);
      }
      const m0 = fit.sticks.find((/** @type {any} */ s) => s.off === 0 && s.found);
      // the peak width of the simulation, as the form or the file gave it (the engine merged the fine structure with it)
      const R = fit.params.find((/** @type {any} */ q) => q.name === "r200"), wd = p.iso.fw && p.iso.fw.v > 0 ? { v: p.iso.fw.v, unit: p.iso.fw.mode === "ppm" ? "ppm" : "Da", def: p.iso.def } : null;
      const wtxt = !hr ? "" : wd ? " " + (wd.def && wd.def !== "fwhm" ? T("hr.iso.widthDef", wd) : T("hr.iso.width", wd)) : R && R.value > 0 ? " " + T("hr.iso.res", { R: Math.round(R.value) }) : "";
      notes.push(T("iso.fit.legend", { formula: fmtFormula(fit.formula), adduct: fmtAdduct(fit.adduct) + wtxt, scale: HOW[fit.scale.how] ? HOW[fit.scale.how]() : fit.scale.how, score: fit.score.value.toFixed(2), found: fit.score.found, sticks: fit.score.sticks,
        shift: m0 ? T("iso.fit.shift", { v: hr ? sg(m0.d_mz_ppm, 1) + " ppm" : sg(m0.d_mz_da, 2) + " Da" }) : T("iso.fit.noMono") }));
    }
    g.restore(); g.font = fpx(12);
    return notes.map(n => `<span title="${EH(T("iso.fit.labels", null))}"><i style="background:${col}"></i><bdi>${n}</bdi></span>`).join("");
  }
  return { fits, set, draw: paint, engine };
})();
/** @type {any} */ (window).ISOOVER = ISOOVER;
