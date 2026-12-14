// @ts-check
// «UV peak purity» of a DAD trace: every spectrum across one UV peak against the apex spectrum (`dad-purity/1`, the function `mzlab-cli dad purity` calls:
// /api/uvpurity, item_pda_purity of the engine .wasm on the site, the `lr_pda_purity` op in the app). The angles, the noise threshold and the verdict per
// spectrum are the engine's; JS only draws them. Loaded on first use by the right-click entry of eventi.js; window.DADPUR.open(k, rt0, rt1, shift).

const R_ = /** @type {any} */ (window);
const tr = (/** @type {string} */ k, /** @type {any} */ a) => R_.I18N.t(k, a);
const n3 = (/** @type {number} */ x) => R_.I18N.num(+x.toFixed(3));

/** Draws the angle of each spectrum to the apex, the threshold dashed and the spectra over it as dots; the peak itself as a faint fill behind.
 * @param {HTMLCanvasElement} cv @param {any} doc @param {number} shift minutes added to the DAD time, as the chromatogram shows it */
function plot(cv, doc, shift) {
  const pts = doc.points, cmp = pts.filter((/** @type {any} */ p) => p.compared);
  cv.setAttribute("aria-label", tr("uvpur.plot.aria"));
  R_.TDATI.describe(cv, tr("uvpur.plot.desc", { n: doc.summary.n_compared, over: doc.summary.n_over }));
  R_.TDATI.addButton(cv, () => ({ title: tr("uvpur.plot.aria"), head: [tr("uvpur.col.rt"), tr("uvpur.col.h"), tr("uvpur.col.sim"), tr("uvpur.col.angle"), tr("uvpur.col.thr")], rowHeader: true,
    rows: pts.map((/** @type {any} */ p) => [R_.TDATI.num(p.rt + shift, 3), R_.TDATI.num(p.height, 3), p.compared ? R_.TDATI.num(p.similarity, 5) : "", p.compared ? R_.TDATI.num(p.angle_deg, 2) : "", p.compared ? R_.TDATI.num(p.threshold_deg, 2) : ""]) }));
  cv.dataset.over = String(doc.summary.n_over);
  if (!pts.length) return;
  const s = setup(cv), g = s.g, W = s.W, H = s.H, ml = 44, mr = 14, mt = 22, mb = 30, base = H - mb, span = base - mt;
  const t0 = pts[0].rt, t1 = pts[pts.length - 1].rt || t0 + 1, X = (/** @type {number} */ t) => ml + (t - t0) / (t1 - t0 || 1) * (W - ml - mr);
  const top = Math.max(1, ...cmp.map((/** @type {any} */ p) => Math.max(p.angle_deg, p.threshold_deg))) * 1.15, Y = (/** @type {number} */ a) => base - a / top * span;
  const hmax = Math.max(...pts.map((/** @type {any} */ p) => p.height), 1e-9);
  g.clearRect(0, 0, W, H); g.fillStyle = css("--panel"); g.fillRect(0, 0, W, H); g.font = fpx(12);
  g.globalAlpha = 0.12; g.fillStyle = css("--ink"); g.beginPath(); g.moveTo(X(t0), base);
  for (const p of pts) g.lineTo(X(p.rt), base - Math.max(0, p.height) / hmax * span);
  g.lineTo(X(t1), base); g.closePath(); g.fill(); g.globalAlpha = 1;
  const line = (/** @type {string} */ key, /** @type {number[]} */ dash, /** @type {string} */ col) => {
    g.setLineDash(dash); g.strokeStyle = col; g.lineWidth = 1.6; g.beginPath();
    cmp.forEach((/** @type {any} */ p, /** @type {number} */ i) => (i ? g.lineTo : g.moveTo).call(g, X(p.rt), Y(p[key])));
    g.stroke(); g.setLineDash([]);
  };
  line("threshold_deg", [5, 4], css("--muted")); line("angle_deg", [], css("--lv1"));
  g.fillStyle = css("--lv3b");
  for (const p of cmp) if (p.over) { g.beginPath(); g.arc(X(p.rt), Y(p.angle_deg), 3.5, 0, 7); g.fill(); }
  const mut = css("--muted"); g.strokeStyle = mut; g.fillStyle = mut; g.lineWidth = 1; g.beginPath(); g.moveTo(ml, base); g.lineTo(W - mr, base); g.moveTo(ml, mt); g.lineTo(ml, base); g.stroke();
  g.textAlign = "center"; [t0, (t0 + t1) / 2, t1].forEach(t => g.fillText(n3(t + shift), X(t), base + 16));
  g.textAlign = "right"; [0, top / 2, top].forEach(a => g.fillText(R_.I18N.num(+a.toFixed(1)) + "°", ml - 4, Y(a) + 4));
  [["uvpur.lg.angle", "--lv1"], ["uvpur.lg.thr", "--muted"]].forEach(([k, c], i) => { g.fillStyle = css(c); g.fillText(tr(k), W - mr - 4, mt - 6 + i * 15); });
}

/** The verdict line of the document. @param {any} doc */
const verdict = doc => doc.summary.n_compared < 2 ? tr("uvpur.none", { pct: Math.round(doc.params[0].value * 100) })
  : doc.summary.n_over ? tr("uvpur.impure", { n: doc.summary.n_over, m: doc.summary.n_compared }) : tr("uvpur.pure");

/** Asks the engine for the purity of rt0..rt1 of file k (DAD time) and shows it in the big dialog. @param {number|string} k @param {number} rt0 @param {number} rt1 @param {number} shift */
async function open(k, rt0, rt1, shift) {
  const r = await fetch(`api/uvpurity?k=${encodeURIComponent(k)}&rt0=${rt0}&rt1=${rt1}`), doc = await r.json();
  if (doc.error) { if (R_.toast) R_.toast(doc.error_key ? tr(doc.error_key, doc.params || {}) : tr("uv.error")); return null; }
  const sm = doc.summary;
  big(tr("uvpur.title", { rt0: n3(rt0 + shift), rt1: n3(rt1 + shift) }), h`<div class="uvpur">
    <div class="cos${sm.n_over ? " bad" : ""}" role="status" id="uvpur-verdict">${verdict(doc)}</div>
    <p class="sm" title="${tr("uvpur.tip")}">${tr("uvpur.sum", { sim: R_.I18N.num(+sm.min_similarity.toFixed(5)), ang: R_.I18N.num(+sm.max_angle_deg.toFixed(2)), thr: R_.I18N.num(+sm.threshold_at_max_deg.toFixed(2)), noise: n3(doc.noise_mau) })}</p>
    <canvas class="mirror" id="uvpur-cv"></canvas></div>`, () => {
    const cv = /** @type {HTMLCanvasElement} */ (document.querySelector("#uvpur-cv"));
    if (cv) requestAnimationFrame(() => plot(cv, doc, shift));
  });
  return doc;
}

R_.DADPUR = { open };
