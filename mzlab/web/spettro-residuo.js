// @ts-check
// «A − B» of the card «Compare two MS² spectra»: side A minus the scaled reference B (`residual/1`, the function `mzlab-cli spectrum residual` calls: the library
// .wasm on the site, the `specresidual` op in the app). JS draws the classes and hands the remainder to the library search; the pairs, the scale and the classes
// are the engine's. Loaded on first use by spettro-confronto.js; window.SPRES.run(out, params, sides, file).

const R_ = /** @type {any} */ (window);
const tr = (/** @type {string} */ k, /** @type {any} */ a) => R_.I18N.t(k, a);
const RBASE = /Windows/.test(navigator.userAgent) ? "http://mzlab.localhost/" : "mzlab://localhost/";
const num4 = (/** @type {number} */ x) => R_.I18N.num(+x.toFixed(4));
/** the colour of each class: the left part in the matched blue, the excess of a shared peak in vermilion, the explained part muted */
/** the source of the scale as the summary words it */
const SRC = /** @type {Record<string, string>} */ ({ fitted: "spres.src.fitted", given: "spres.src.given", no_pairs: "spres.src.none" });
const COLOUR = { left: "--lv1", shared: "--lv3b", explained: "--muted" };

/** The `residual/1` text of two sides: the `specresidual` op of the app, the library .wasm on the site. @param {string} params @param {string} sides */
async function residual(params, sides) {
  if (R_.MZLAB_DESKTOP) {
    const r = await fetch(RBASE + "rpc", { method: "POST", body: JSON.stringify({ op: "specresidual", params, sides }) });
    const x = await r.text();
    if (r.status !== 200) { let j = null; try { j = JSON.parse(x); } catch (_) { /* plain text */ } throw j ? R_.I18N.err(j) : new Error(x); }
    return x;
  }
  return (await R_.LIB.call("residual", { params, sides })).text;
}

/** Draws each peak of A: the part the reference explains muted, what is left on top in the colour of its class; `cv.dataset.bars` holds what is drawn.
 * @param {HTMLCanvasElement} cv @param {any} doc */
function sticks(cv, doc) {
  const pk = doc.peaks, top = maxOf(pk.map((/** @type {any} */ p) => p.y), 0) || 1;
  cv.setAttribute("aria-label", tr("spres.plot.aria"));
  R_.TDATI.describe(cv, tr("spres.plot.desc", { n: pk.length, left: doc.counts.left, shared: doc.counts.shared }));
  R_.TDATI.addButton(cv, () => ({ title: tr("spres.plot.aria"), head: [tr("spcmp.col.mz"), tr("spcmp.col.int"), tr("spres.col.class"), tr("spres.col.left")], rowHeader: true,
    rows: pk.map((/** @type {any} */ p) => [R_.TDATI.num(p.mz, 4), R_.TDATI.num(p.y, 4), tr("spres.class." + p.class), R_.TDATI.num(p.left, 4)]) }));
  cv.dataset.bars = JSON.stringify(pk.map((/** @type {any} */ p) => [p.mz, p.class, +(p.left / top).toFixed(4)]));
  if (!pk.length) return;
  const s = setup(cv), g = s.g, W = s.W, H = s.H, ml = 44, mr = 14, mt = 22, mb = 30, base = H - mb, span = base - mt;
  const mz = pk.map((/** @type {any} */ p) => p.mz), lo = Math.floor(minOf(mz) / 10) * 10 - 5, hi = Math.ceil(maxOf(mz) / 10) * 10 + 5, X = (/** @type {number} */ m) => ml + (m - lo) / (hi - lo) * (W - ml - mr);
  g.clearRect(0, 0, W, H); g.fillStyle = css("--panel"); g.fillRect(0, 0, W, H); g.font = fpx(12);
  for (const p of pk) {
    const x = X(p.mz), yAll = base - p.y / top * span, yLeft = base - p.left / top * span;
    g.lineWidth = 1.3; g.strokeStyle = css(COLOUR.explained); g.beginPath(); g.moveTo(x, base); g.lineTo(x, yAll); g.stroke();
    if (p.left > 0) { g.lineWidth = 2.5; g.strokeStyle = css(COLOUR[/** @type {"left" | "shared"} */ (p.class)]); g.beginPath(); g.moveTo(x, base); g.lineTo(x, yLeft); g.stroke(); }
    if (p.y / top > 0.08) { g.fillStyle = css("--ink"); g.textAlign = "center"; g.fillText(num4(p.mz), x, yAll - 5); }
  }
  const mut = css("--muted"); g.strokeStyle = mut; g.fillStyle = mut; g.lineWidth = 1; g.textAlign = "center"; g.beginPath(); g.moveTo(ml, base); g.lineTo(W - mr, base); g.stroke();
  const step = [1, 2, 5, 10, 20, 25, 50, 100, 200].find(v => (hi - lo) / v <= 9) || 500;
  for (let v = Math.ceil(lo / step) * step; v <= hi; v += step) g.fillText(String(v), X(v), base + 16);
  g.textAlign = "right";
  [["left", "spres.class.left"], ["shared", "spres.class.shared"], ["explained", "spres.class.explained"]].forEach(([c, k], i) => { g.fillStyle = css(COLOUR[/** @type {"left"} */ (c)]); g.fillText(tr(k), W - mr - 4, mt - 6 + i * 15); });
}

/** The query «What is it?» searches: the remainder of A as peaks. @param {any} doc @param {any} f */
const remainderQuery = (doc, f) => ({ peaks: doc.peaks.filter((/** @type {any} */ p) => p.left > 0).map((/** @type {any} */ p) => [p.mz, p.left]), prec: doc.a.precursor, pol: f && f.polarity === "positive" ? 1 : f && f.polarity === "negative" ? -1 : 0,
  f, rt: null, title: tr("spres.query", { name: doc.a.name || "" }) });

/** Shows the document in `out`. @param {HTMLElement} out @param {any} doc @param {any} f */
function show(out, doc, f) {
  const sc = doc.scale, pct = (doc.left_fraction * 100).toFixed(1);
  const rows = doc.peaks.map((/** @type {any} */ p) => `<tr><td class="num">${num4(p.mz)}</td><td class="num">${num4(p.y)}</td><td class="num">${p.scaled == null ? "" : num4(p.scaled)}</td><td>${EH(tr("spres.class." + p.class))}${p.pair === "shifted" ? " ↔" : ""}</td><td class="num">${num4(p.left)}</td></tr>`).join("");
  const why = doc.search_offered ? "" : tr("spres.search.why", { min: (doc.params.min_left * 100).toFixed(0) });
  out.innerHTML = `<div class="cos" role="status">${EH(tr("spres.left", { pct }))}</div>
    <p class="sm">${EH(tr("spres.summary", { scale: num4(sc.value), src: tr(SRC[sc.source]), n: sc.pairs_used, pairs: doc.n_pairs, shift: num4(doc.shift.da) }))}
      <span class="muted" title="${EH(tr("spres.note.tip"))}">${EH(tr("spres.note"))}</span></p>
    <p><button type="button" id="spres-search"${doc.search_offered ? "" : ` aria-disabled="true" style="opacity:.45;cursor:default"`} title="${EH(why || tr("spres.search.tip"))}">${EH(tr("spres.search"))}</button></p>
    <canvas class="mirror" id="spres-cv"></canvas>
    <div class="tbl"><table><tr><th class="num">${tr("spcmp.col.mz")}</th><th class="num">${tr("spcmp.col.int")}</th><th class="num">${tr("spres.col.ref")}</th><th>${tr("spres.col.class")}</th><th class="num">${tr("spres.col.left")}</th></tr>${rows}</table></div>`;
  const cv = /** @type {HTMLCanvasElement} */ (out.querySelector("#spres-cv"));
  sticks(cv, doc);
  /** @type {HTMLButtonElement} */ (out.querySelector("#spres-search")).onclick = async () => { if (!doc.search_offered) return; await loadScript("m:libreria-finestra.js"); R_.LIBWIN.whatIs({ k: f && f.k }, remainderQuery(doc, f)); };
  return () => sticks(cv, doc);
}

/** Runs the engine on the two sides and shows the result in `out`; returns the redraw for a resize. @param {HTMLElement} out @param {string} params @param {string} sides @param {any} f */
async function run(out, params, sides, f) {
  return show(out, JSON.parse(await residual(params, sides)), f);
}

R_.SPRES = { run };
