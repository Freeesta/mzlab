// @ts-check
// TPMINE-PRIVATE  TPKIN: the kinetics chart of the «Slots» tab. It draws a `kin-series/1` (Rust, `table kinetics`) and computes nothing: per condition the mean of the normalised area and of
// the normalised height against time with SD bars, the replicate points on top (`absent` a hollow point at 0, `na` no point), `n` per point in the data table (key T). Texts in English; colours
// Okabe-Ito with a marker per condition so that colour is never the only cue; no animation.
//   TPKIN.draw(box, kin) -> boolean (false when there is nothing to draw)
(() => {
  "use strict";
  const G = /** @type {any} */ (window);
  const COL = ["#0072B2", "#E69F00", "#009E73", "#D55E00", "#CC79A7", "#56B4E9", "#F0E442", "#000000"];
  const esc = (/** @type {any} */ s) => String(s ?? "").replace(/[&<>"]/g, c => /** @type {any} */ ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  const W = 230, H = 150, L = 34, R = 8, T = 8, B = 28;
  /** a marker per condition @param {number} i @param {number} x @param {number} y @param {string} col @param {boolean} hollow */
  function mark(i, x, y, col, hollow) {
    const f = hollow ? `fill="var(--panel)" stroke="${col}" stroke-width="1.5"` : `fill="${col}" stroke="var(--ink)" stroke-width=".6"`, r = 3.5, s = i % 3;
    if (s === 0) return `<circle cx="${x}" cy="${y}" r="${r}" ${f}/>`;
    if (s === 1) return `<rect x="${x - r}" y="${y - r}" width="${2 * r}" height="${2 * r}" ${f}/>`;
    return `<path d="M${x} ${y - r - 1}L${x + r + 1} ${y + r}L${x - r - 1} ${y + r}Z" ${f}/>`;
  }
  /** one panel: `measure` is `area` or `height` */
  function panel(/** @type {any} */ kin, /** @type {"area" | "height"} */ measure) {
    const ts = /** @type {number[]} */ ([]);
    for (const c of kin.conditions) for (const p of c.points) if (!ts.includes(p.t)) ts.push(p.t);
    ts.sort((a, b) => a - b);
    const t0 = ts[0], t1 = ts[ts.length - 1], span = t1 > t0 ? t1 - t0 : 1;
    const x = (/** @type {number} */ t) => L + ((t - t0) / span) * (W - L - R), y = (/** @type {number} */ v) => T + (1 - Math.min(Math.max(v, 0), 1.1) / 1.1) * (H - T - B);
    let s = `<svg class="tpk" viewBox="0 0 ${W} ${H}" width="100%" role="img" aria-label="${measure} over time, normalised">`;
    s += `<style>.tpk text{font:10px system-ui,sans-serif;fill:var(--ink)}.tpk .mut{fill:var(--muted)}.tpk .ax{stroke:var(--muted);stroke-width:1;fill:none}.tpk .ln{fill:none;stroke-width:1.8}.tpk .sd{stroke-width:1.2}</style>`;
    for (const v of [0, 0.5, 1]) s += `<line class="ax" x1="${L}" x2="${W - R}" y1="${y(v)}" y2="${y(v)}" opacity=".35"/><text class="mut" x="${L - 4}" y="${y(v) + 3}" text-anchor="end">${v}</text>`;
    s += `<line class="ax" x1="${L}" x2="${W - R}" y1="${H - B}" y2="${H - B}"/>`;
    for (const t of ts) s += `<text class="mut" x="${x(t)}" y="${H - B + 12}" text-anchor="middle">${+t.toFixed(2)}</text>`;
    s += `<text class="mut" x="${(L + W - R) / 2}" y="${H - 3}" text-anchor="middle">time, min</text>`;
    kin.conditions.forEach((/** @type {any} */ c, /** @type {number} */ i) => {
      const col = COL[i % COL.length], line = c.points.filter((/** @type {any} */ p) => p[measure].mean_norm != null);
      if (line.length > 1) s += `<polyline class="ln" stroke="${col}" points="${line.map((/** @type {any} */ p) => `${x(p.t)},${y(p[measure].mean_norm)}`).join(" ")}"/>`;
      for (const p of c.points) {
        const m = p[measure];
        if (m.sd_norm != null && m.mean_norm != null) s += `<path class="sd" stroke="${col}" d="M${x(p.t)} ${y(m.mean_norm - m.sd_norm)}V${y(m.mean_norm + m.sd_norm)}M${x(p.t) - 3} ${y(m.mean_norm - m.sd_norm)}H${x(p.t) + 3}M${x(p.t) - 3} ${y(m.mean_norm + m.sd_norm)}H${x(p.t) + 3}"/>`;
        for (const r of p.replicates) {
          const v = r[measure + "_norm"];
          if (v != null) s += mark(i, x(p.t), y(v), col, r.state === "absent");
        }
      }
    });
    return s + "</svg>";
  }
  const num = (/** @type {any} */ v) => (v == null ? "" : String(+Number(v).toPrecision(4)));
  /** the data of the chart as the rows of the table of TDATI: one row per condition, time and measure */
  function table(/** @type {any} */ kin) {
    const rows = /** @type {string[][]} */ ([]);
    for (const c of kin.conditions) for (const p of c.points) for (const m of /** @type {const} */ (["area", "height"])) {
      const q = p[m]; rows.push([c.condition, String(+p.t.toFixed(3)), m, q.state, String(q.n), num(q.mean), num(q.sd), num(q.mean_norm), num(q.sd_norm)]);
    }
    return { head: ["Condition", "Time (min)", "Measure", "State", "n", "Mean", "SD", "Mean (norm.)", "SD (norm.)"], rows };
  }
  /** draws the two panels and the legend into `box` @param {HTMLElement} box @param {any} kin */
  function draw(box, kin) {
    if (!kin || !kin.conditions || !kin.conditions.some((/** @type {any} */ c) => c.points.length)) return false;
    const leg = kin.conditions.map((/** @type {any} */ c, /** @type {number} */ i) => `<li><svg width="12" height="12" viewBox="-6 -6 12 12" aria-hidden="true">${mark(i, 0, 0, COL[i % COL.length], false)}</svg> ${esc(c.condition)}</li>`).join("");
    box.innerHTML = `<div class="tpk-two"><figure><figcaption>Area</figcaption>${panel(kin, "area")}</figure><figure><figcaption>Height</figcaption>${panel(kin, "height")}</figure></div><ul class="tpk-leg">${leg}</ul>`
      + `<p class="tpsl-p m">Each measure divided by its row maximum; mean ± SD of the replicates with a number, hollow point = absent. n per point: press T.</p>`;
    const d = table(kin), desc = `Area and height over time for ${kin.conditions.length} condition${kin.conditions.length === 1 ? "" : "s"}, normalised to the row maximum.`;
    box.querySelectorAll("svg.tpk").forEach(el => {
      if (G.TDATI) { G.TDATI.describe(el, desc); G.TDATI.addButton(el, () => ({ title: "Kinetics", head: d.head, rows: d.rows }), true); } else el.setAttribute("tabindex", "0");
    });
    return true;
  }
  if (!document.getElementById("tpk-css")) {
    const s = document.createElement("style"); s.id = "tpk-css";
    s.textContent = ".tp .tpk-two{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px}.tp .tpk-two figure{margin:0;min-width:0}.tp .tpk-two figcaption{font-size:11px;font-weight:600}.tp .tpk-leg{display:flex;flex-wrap:wrap;gap:2px 10px;margin:2px 0;padding:0;list-style:none;font-size:11px}.tp .tpk-leg li{display:inline-flex;align-items:center;gap:3px}";
    document.head.appendChild(s);
  }
  G.TPKIN = { draw, table };
})();
