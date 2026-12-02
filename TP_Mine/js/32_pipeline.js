// @ts-strict
// TPMINE-PRIVATE  Panel «Pipeline» of mzFinder (window.PIPE): the six numbers of the feature pipeline with the proof of every estimated value, the preview on one file (number of
// features, histogram of the heights, three XIC with their edges) and the gate of quality (data/cancello.json, an internal datum: it closes no view). The engine is crates/mzlab-feat-wasm run by feat-worker.js (the .wasm are
// fetched only when the panel is opened); the .mzidx files are the ones in OPFS (mzlab/idx/). Texts follow the convention of mzFinder (English, no lang/ keys, except the messages of the worker).
(() => {
  "use strict";
  const esc = s => String(s ?? "").replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const sci = x => (x >= 1e4 || (x > 0 && x < 0.01) ? Number(x).toExponential(1).replace("e+", "e") : String(+Number(x).toPrecision(3)));
  const DEF = { ppm: 5, floor: 2e4, min_height: 2e5, min_points: 5, rt_tol: 0.1, fill: true };
  /** @type {any} */ const st = { pool: null, crate: "", gate: null, files: [], prev: null, auto: { floor: true, ppm: false }, proofs: null, busy: false };
  let dlg = null, pform = null;
  const hooks = [];                       // called after the list of files was read again (the section «Run» refreshes its treatment times)
  const $ = q => dlg.querySelector(q);
  const say = (t, err) => { const e = $("#pipe-msg"); if (e) { e.textContent = t || ""; e.className = err ? "err" : "mut"; } };
  const CSS = `#pipe{width:min(1100px,97vw);max-width:97vw;max-height:94vh;padding:12px 14px;border:1px solid var(--line);border-radius:8px;background:var(--panel);color:var(--ink)}
#pipe::backdrop{background:rgba(0,0,0,.35)}#pipe h3,#pipe h4{margin:0}#pipe .top{display:flex;align-items:center;gap:8px}#pipe .top h3{flex:1}#pipe .mut{color:var(--muted);font-size:12px}#pipe .err{color:var(--bad);font-size:12px}
#pipe .row{display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin:6px 0}#pipe .gate{padding:6px 10px;border:1px solid var(--line);border-left:3px solid var(--warn);border-radius:6px;margin:6px 0}#pipe .gate.ok{border-left-color:var(--accent)}
#pipe .par{display:grid;grid-template-columns:repeat(auto-fill,minmax(250px,1fr));gap:8px;margin:8px 0}#pipe .par label{display:flex;flex-direction:column;gap:2px;font-size:12px}#pipe .par input,#pipe .par select{min-height:28px;width:100%;box-sizing:border-box}
#pipe .par .why{color:var(--muted);font-size:11px}#pipe button{min-height:28px;min-width:28px}#pipe details{margin:6px 0}#pipe summary{cursor:pointer;min-height:28px;line-height:28px}
#pipe .charts{display:grid;grid-template-columns:repeat(auto-fill,minmax(300px,1fr));gap:12px;margin-top:8px}#pipe .ch{border:1px solid var(--line);border-radius:6px;padding:6px}#pipe svg{width:100%;height:auto;display:block}
#pipe svg .ax{stroke:var(--line);fill:none}#pipe svg .bar{fill:var(--accent)}#pipe svg .mk{stroke:var(--warn);stroke-width:2;stroke-dasharray:5 3}#pipe svg .ln{stroke:var(--accent);fill:none;stroke-width:1.5}
#pipe svg .eg{stroke:var(--ink);stroke-dasharray:2 3}#pipe svg text{fill:var(--muted);font-size:10px}#pipe .proof{margin:4px 0;font-size:12px}`;

  /** state of the gate of quality, an internal datum: `validated` / `validatedTable` say whether `vista_candidati` / `vista_tabella` were measured true on the crate version of the .wasm loaded (cancello/2, cancello/1 also read). No view is closed by it: `ok` and `table` are always true */
  function gateState(c, crate) {
    const open = { ok: true, table: true };
    if (!c) return { ...open, validated: false, validatedTable: false, why: "absent" };
    if (c.format !== "cancello/1" && c.format !== "cancello/2") return { ...open, validated: false, validatedTable: false, why: "format" };
    const same = String(c.crate_version) === String(crate), cand = c.vista_candidati === true, tab = (c.format === "cancello/2" ? c.vista_tabella : c.vista_candidati) === true;
    const validatedTable = tab && same;
    if (!cand) return { ...open, validated: false, validatedTable, why: "closed", c };
    if (!same) return { ...open, validated: false, validatedTable, why: "stale", c };
    return { ...open, validated: true, validatedTable, why: "open", c };
  }
  function readGate(files) {
    const b = files && files["cancello.json"];
    if (!b) return null;
    try { return JSON.parse(typeof b === "string" ? b : new TextDecoder().decode(b)); } catch (_) { return { format: "?" }; }
  }

  /** the .mzidx files in OPFS (mzlab/idx/), by name (not the `.cen.mzidx` of mzFinder, a second index of the same sample) */
  async function listIdx() {
    try {
      if (window.MZLAB_DESKTOP) return await (await getPool()).listIdx();       // the app: the index folder, through the native pool
      let d = await navigator.storage.getDirectory();
      for (const p of ["mzlab", "idx"]) d = await d.getDirectoryHandle(p);
      const out = [];
      for await (const [name, h] of /** @type {any} */ (d).entries()) if (h.kind === "file" && name.endsWith(".mzidx") && !name.endsWith(".cen.mzidx")) out.push(name);
      return out.sort();
    } catch (_) { return []; }
  }

  /** the pool of workers, created on the first use; the .wasm come from static/wasm-feat/manifest.json */
  async function getPool() {
    if (st.pool) return st.pool;
    if (window.MZLAB_DESKTOP) {      // the app: the native routes feat/* (feat-desktop-pool.js), no wasm-feat/ and no OPFS
      const mod = await import(URL.createObjectURL(new Blob([window.QTOOLS.ctx.files["feat-desktop-pool.js"]], { type: "text/javascript" })));
      st.pool = mod.createDesktopPool({ notify: (k, p) => say(msg(k, p)) });
      st.crate = await st.pool.crateVersion();
      return st.pool;
    }
    const c = window.QTOOLS.ctx, u = p => new URL("wasm-feat/" + p, c.base).href;
    const man = await (await fetch(u("manifest.json"))).json();
    const url = URL.createObjectURL(new Blob([c.files["feat-worker.js"]], { type: "text/javascript" }));
    const mod = await import(url);
    const w = m => ({ jsUrl: u(m.js), wasmUrl: u(m.wasm), sha256: m.sha256 });
    st.pool = mod.createFeatPool({ workerUrl: url, size: 1, wasm: { feat: w(man.feat), proofs: w(man.proofs), ...(man.table ? { table: w(man.table) } : {}), ...(man.untargeted ? { untargeted: w(man.untargeted) } : {}), ...(man.attributio ? { attributio: w(man.attributio) } : {}), ...(man.interp ? { interp: w(man.interp) } : {}) }, notify: (k, p) => say(msg(k, p)) });
    st.crate = await st.pool.crateVersion();
    return st.pool;
  }
  /** the Auto / Reset button of a field: the value is back to the descriptor default and the estimate is followed again */
  function onReset(id) {
    if (id === "floor") st.auto.floor = true;
    if (id === "ppm") st.auto.ppm = false;
    if (st.prev && (id === "floor" || id === "ppm")) suggest(st.prev); else if (id === "floor") $("#pipe-floor-why").textContent = "default";
  }
  const sync = () => { if (pform) pform.sync(); };
  const msg = (key, params) => /** @type {any} */ (window).TE(key, params);

  /** puts the parameters of a recipe (the `params` of a record) into the form; a floor that is not in the recipe stays the estimated one */
  function apply(p) {
    const set = (id, v) => { if (v != null) $(id).value = v; };
    set("#pipe-ppm", p.ppm); set("#pipe-hmin", p.min_height); set("#pipe-npts", p.min_points); set("#pipe-rt", p.rt_tol); set("#pipe-pol", p.polarity); set("#pipe-mode", p.mode);
    if (p.engine === "untargeted") { applyUnt(p); return; }
    if ($("#pipe-engine")) { $("#pipe-engine").value = "finder"; engineChanged(); }
    if (typeof p.fill === "boolean") $("#pipe-fill").checked = p.fill;
    st.auto.floor = p.floor == null; if (p.floor != null) { $("#pipe-floor").value = p.floor; $("#pipe-floor-why").textContent = "chosen"; }
    if ($("#pipe-nominal")) { const on = p.preset === "nominal"; if (on !== $("#pipe-nominal").checked) { $("#pipe-nominal").checked = on; nominalSwitch(on); } if (on) $("#pipe-nom").hidden = false; }
    sync();
  }
  /** values of the six parameters (+ Advanced) from the form; `floor` is left out while it is the estimated one */
  function values() {
    const n = id => +$(id).value, v = { polarity: n("#pipe-pol"), mode: $("#pipe-mode").value, ppm: n("#pipe-ppm"), min_height: n("#pipe-hmin"), min_points: n("#pipe-npts"), rt_tol: n("#pipe-rt"), fill: $("#pipe-fill").checked };
    v.floor = n("#pipe-floor");
    return v;
  }
  // engine «untargeted» (mzmine 3.9.0 algorithms in Rust, crates/mzlab-feat/src/untargeted): [label of mzmine] next to each name; admin only
  const UNT = [["noise", "adap", "noise", "Noise level [mass detector]", 10000], ["tol_ppm", "adap", "tol_ppm", "Mass tolerance (ppm) [ADAP]", 5], ["min_highest", "adap", "min_highest", "Min. highest intensity [ADAP]", 30000],
    ["min_group", "adap", "min_group_intensity", "Min. group intensity [ADAP]", 10000], ["min_cons", "adap", "min_consecutive", "Min. consecutive scans [ADAP]", 5],
    ["chrom", "resolve", "chrom_threshold", "Chromatographic threshold [resolver]", 0.85], ["srt", "resolve", "search_rt", "Search RT range (min) [resolver]", 0.1], ["minratio", "resolve", "min_ratio", "Min. ratio of peak top/edge [resolver]", 1.7],
    ["minabs", "resolve", "min_abs_height", "Min. absolute height [resolver]", 30000], ["jppm", "join", "tol_ppm", "m/z tolerance (ppm) [join aligner]", 5], ["jrt", "join", "rt_tol", "RT tolerance (min) [join aligner]", 0.2],
    ["grt", "gap", "rt_tol", "RT tolerance (min) [gap filling]", 0.2]];
  const untOn = () => !!$("#pipe-engine") && $("#pipe-engine").value === "untargeted";
  function untValues() {
    const o = { engine: "untargeted", polarity: +$("#pipe-pol").value, adap: {}, resolve: {}, join: {}, gap: {} };
    for (const [id, sec, key] of UNT) { const x = parseFloat($("#pipe-u-" + id).value); if (Number.isFinite(x) && x >= 0) o[sec][key] = x; }
    return o;
  }
  function applyUnt(p) {
    $("#pipe-engine").value = "untargeted"; engineChanged();
    if (p.polarity != null) $("#pipe-pol").value = p.polarity;
    for (const [id, sec, key] of UNT) if (p[sec] && p[sec][key] != null) $("#pipe-u-" + id).value = p[sec][key];
  }
  function engineChanged() { const u = untOn(); $("#pipe-unt").hidden = !u; $("#pipe-fin").hidden = u; $("#pipe-go").disabled = u; }
  const recipe = v => { if (untOn()) return JSON.stringify(untValues()); const o = { polarity: v.polarity, mode: v.mode, ppm: v.ppm, min_height: v.min_height, min_points: v.min_points, rt_tol: v.rt_tol, fill: v.fill };
    const nom = nominalOn() && PF().nominal(steps()), same = (a, b) => +a === +b;
    if (!st.auto.floor && v.floor > 0 && !(nom && same(v.floor, nom.params.floor))) o.floor = v.floor;
    if (nom) { o.preset = "nominal"; if (same(v.min_height, nom.params.min_height)) delete o.min_height; }     // the profile writes these two: the recipe leaves them to it, so the page and `--params '{"preset":"nominal"}'` give the same bytes
    return JSON.stringify(o); };
  const PF = () => /** @type {any} */ (window).PIPEFORM, steps = () => PF().load(window.QTOOLS.ctx.files);
  const nominalOn = () => { const c = $("#pipe-nominal"); return !!c && c.checked && !$("#pipe-nom").hidden; };
  /** the profile is offered only for a file measured at unit resolution (`unit` of the preview); switching it on shows its numbers in the two fields it writes, switching it off puts back what was there */
  function nominalSwitch(on) {
    const n = PF().nominal(steps()), f = $("#pipe-floor"), h = $("#pipe-hmin");
    if (!n) return;
    if (on) { st.nom = { floor: f.value, auto: st.auto.floor, hmin: h.value }; f.value = n.params.floor; h.value = n.params.min_height; st.auto.floor = false; $("#pipe-floor-why").textContent = "set by the profile"; }
    else if (st.nom) { f.value = st.nom.floor; h.value = st.nom.hmin; st.auto.floor = st.nom.auto; st.nom = null; if (st.prev) suggest(st.prev); }
    sync(); showHint();
  }

  // ------------------------------------------------------------ charts (SVG, the data in a table through TDATI)
  const W = 320, H = 150, M = { l: 34, r: 8, t: 8, b: 22 };
  function chart(box, svg, title, desc, table) {
    box.innerHTML = `<h4>${esc(title)}</h4>${svg}`;
    const el = box.querySelector("svg"); el.setAttribute("role", "img"); el.setAttribute("aria-label", title);
    if (window.TDATI) { TDATI.describe(el, desc); TDATI.addButton(el, () => ({ title, head: table.head, rows: table.rows })); }
  }
  /** histogram of log10 values: bars of the counts (square root), a dashed mark at `mark` (an intensity) */
  function histSvg(h, mark) {
    const c = h.counts, first = Math.max(0, c.findIndex(x => x > 0)), last = Math.max(first, c.findLastIndex(x => x > 0));      // no count above 0 (a file with no noise lump): one empty bar, never an index past the end
    const n = last - first + 1, top = Math.max(1, ...c.slice(first, last + 1).map(Math.sqrt)), bw = (W - M.l - M.r) / n;
    let s = `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid meet"><path class="ax" d="M${M.l},${M.t}V${H - M.b}H${W - M.r}"/>`;
    for (let i = first; i <= last; i++) { const bh = (H - M.t - M.b) * Math.sqrt(c[i]) / top; s += `<rect class="bar" x="${(M.l + (i - first) * bw).toFixed(1)}" y="${(H - M.b - bh).toFixed(1)}" width="${Math.max(1, bw - 0.5).toFixed(1)}" height="${bh.toFixed(1)}"/>`; }
    const x = lg => M.l + ((lg - h.lo) / h.step - first) * bw;
    if (mark > 0) s += `<line class="mk" x1="${x(Math.log10(mark)).toFixed(1)}" x2="${x(Math.log10(mark)).toFixed(1)}" y1="${M.t}" y2="${H - M.b}"/>`;
    for (let i = first; i <= last; i++) { const dec = h.lo + i * h.step; if (Math.abs(dec - Math.round(dec)) < 1e-9 && Math.round(dec) % 2 === 0) s += `<text x="${(M.l + (i - first) * bw).toFixed(1)}" y="${H - 8}" text-anchor="middle">1e${Math.round(dec)}</text>`; }
    return s + `<text x="4" y="${M.t + 8}">√n</text></svg>`;
  }
  const histRows = h => h.counts.map((n, i) => [sci(Math.pow(10, h.lo + i * h.step)), String(n)]).filter(r => r[1] !== "0");
  /** XIC of an example with the edges of its feature */
  function xicSvg(e) {
    const x0 = e.x[0], x1 = e.x[e.x.length - 1] || x0 + 1, ym = Math.max(1, ...e.y);
    const X = t => M.l + (t - x0) / (x1 - x0 || 1) * (W - M.l - M.r), Y = v => H - M.b - v / ym * (H - M.t - M.b);
    const d = e.x.map((t, i) => (i ? "L" : "M") + X(t).toFixed(1) + "," + Y(e.y[i]).toFixed(1)).join("");
    return `<svg viewBox="0 0 ${W} ${H}"><path class="ax" d="M${M.l},${M.t}V${H - M.b}H${W - M.r}"/><path class="ln" d="${d}"/>`
      + [e.left, e.right].map(t => `<line class="eg" x1="${X(t).toFixed(1)}" x2="${X(t).toFixed(1)}" y1="${M.t}" y2="${H - M.b}"/>`).join("")
      + `<text x="${M.l}" y="${H - 8}">${esc(x0.toFixed(2))}</text><text x="${W - M.r}" y="${H - 8}" text-anchor="end">${esc(x1.toFixed(2))} min</text><text x="4" y="${M.t + 8}">${esc(sci(ym))}</text></svg>`;
  }

  // ------------------------------------------------------------ preview
  function showProofs(p, f) {
    const ns = p.noise, pp = p.ppm, fw = p.fwhm;
    $("#pipe-proof").innerHTML = (ns ? `<p class="proof"><b>Noise floor ${esc(sci(ns.floor))}</b>: the noise is the lump of the histogram centred on ${esc(sci(ns.mode))} (width σ = ${esc(ns.sigma.toFixed(2))} decades); the floor is 3σ above it (dashed line).</p>` : `<p class="proof">No noise lump in the histogram: no floor can be estimated, the default is kept.</p>`)
      + (pp.value != null ? `<p class="proof"><b>Mass tolerance ${esc(pp.value.toFixed(1))} ppm</b>: three robust sigma (σ = ${esc(pp.sigma.toFixed(2))} ppm) of the m/z scatter of ${pp.n} points of the strongest traces.${pp.capped ? ` The measured scatter is above the ${esc(pp.value.toFixed(0))} ppm ceiling, so the ceiling is used: check the mass calibration of this file.` : ""}</p>` : `<p class="proof">Mass tolerance: too few strong traces (${pp.n} points) to estimate it.</p>`)
      + (fw.value != null ? `<p class="proof"><b>Median peak width ${esc(fw.value.toFixed(3))} min</b> (FWHM of ${fw.n} strong traces).</p>` : `<p class="proof">Peak width: too few strong traces (${fw.n}).</p>`);
    st.proofs = { noise: ns, ppm: pp, fwhm: fw, file: f, floor_chosen: values().floor };
  }
  function render(p) {
    const f = $("#pipe-file").value, hist = $("#pipe-hist"), ex = $("#pipe-ex");
    $("#pipe-n").textContent = `${p.n.toLocaleString("en")} features in ${f} (${(p.ms / 1000).toFixed(1)} s)`;
    showProofs(p, f);
    const mark = st.auto.floor ? (p.noise ? p.noise.floor : 0) : values().floor;
    chart(hist.querySelector(".a"), histSvg(p.intensities, mark), "Intensities of the peaks", `Histogram of the intensities of all the peaks (square root of the counts). The dashed line is the noise floor ${p.noise ? sci(p.noise.floor) : "(none)"}.`,
      { head: ["Intensity (from)", "Peaks"], rows: histRows(p.intensities) });
    chart(hist.querySelector(".b"), histSvg(p.heights, values().min_height), "Heights of the features", `Histogram of the heights of the ${p.n} features (square root of the counts). The dashed line is the minimum height.`,
      { head: ["Height (from)", "Features"], rows: histRows(p.heights) });
    ex.innerHTML = p.examples.map((e, i) => `<div class="ch" id="pipe-x${i}"></div>`).join("");
    p.examples.forEach((e, i) => chart(ex.querySelector("#pipe-x" + i), xicSvg(e), `XIC m/z ${e.mz.toFixed(4)}, RT ${e.rt.toFixed(2)} min`,
      `Ion trace of m/z ${e.mz.toFixed(4)}: height ${sci(e.height)}, apex at ${e.rt.toFixed(2)} min, edges at ${e.left.toFixed(2)} and ${e.right.toFixed(2)} min (dashed lines).`,
      { head: ["RT (min)", "Intensity"], rows: e.x.map((t, k) => [t.toFixed(3), String(Math.round(e.y[k]))]).slice(0, 400) }));
  }
  function suggest(p) {
    if (st.auto.floor && p.noise) $("#pipe-floor").value = sci(p.noise.floor);
    if (!st.auto.ppm && p.ppm.value != null) $("#pipe-ppm").value = p.ppm.value.toFixed(1);
    $("#pipe-floor-why").textContent = st.auto.floor ? (p.noise ? "estimated from the histogram (see below)" : "default") : "chosen";
    sync();
  }
  /** the switch of the profile follows the file previewed: gone (and off) on a high-resolution file */
  function showNominal(unit) {
    const box = $("#pipe-nom");
    if (!box) return;
    if (!unit && $("#pipe-nominal").checked) { $("#pipe-nominal").checked = false; nominalSwitch(false); }
    box.hidden = !unit;
    showHint();
  }
  /** the line under the profile choice: the numbers of the `nominal` member of `estimates/1` for the file previewed, only when it says `hint` and the profile is not already on; nothing is applied */
  async function nominalLine(pool, name) {
    const box = $("#pipe-nominal-hint");
    if (!box) return;
    st.nomHint = null; box.hidden = true;
    try {
      const file = { name, path: "mzlab/idx/" + name };
      const e = pool.estimate ? await pool.estimate(file, "{}") : JSON.parse(await pool.ident("feat", "flow_estimate", { path: file.path, name, params: "{}" })), p = PF().nominalHint(e && e.nominal);   // the app: `feat/estimate`; the site: the `flow_estimate` of the `.wasm` that `features.estimate` runs
      if (p) st.nomHint = p;
    } catch (_) { /* the hint is an extra: a file it cannot read keeps the profile switch without it */ }
    showHint();
  }
  function showHint() {
    const box = $("#pipe-nominal-hint");
    if (!box) return;
    const on = st.nomHint && !$("#pipe-nom").hidden && !$("#pipe-nominal").checked;
    box.hidden = !on; box.textContent = on ? msg("tpmine.pipe.nominal.hint", st.nomHint) : "";
  }
  async function preview() {
    if (st.busy) return;
    const name = $("#pipe-file").value;
    if (!name) return say("No .mzidx file: open an mzML in Data first.", true);
    st.busy = true; say("Reading the file...");
    try {
      const pool = await getPool(), p = await pool.preview({ name, path: "mzlab/idx/" + name }, recipe(values()));
      st.prev = p; st.nomHint = null; showNominal(p.unit === true); suggest(p); render(p); say("");
      if (p.unit === true) await nominalLine(pool, name); else { st.nomHint = null; showHint(); }
    } catch (e) { say(msg(e.key || "error.featFailed", e.params) + (e.key ? "" : " " + (e.message || "")), true); }
    st.busy = false;
  }

  // ------------------------------------------------------------ panel
  const field = (id, label, val, extra = "", why = "") => `<label>${label}<input id="pipe-${id}" type="number" value="${esc(val)}" step="any" ${extra}><span class="why" id="pipe-${id}-why">${why}</span></label>`;
  const admin = () => typeof uipAdminOn === "function" && uipAdminOn();
  function build() {
    const steps = /** @type {any} */ (window).PIPEFORM.load(window.QTOOLS.ctx.files);
    if (!steps) throw new Error("steps-1.json (the step descriptors of the form) is missing");
    const form = /** @type {any} */ (window).PIPEFORM.html(steps);
    dlg = document.createElement("dialog"); dlg.id = "pipe"; dlg.setAttribute("aria-label", "Pipeline"); document.body.appendChild(dlg);
    dlg.innerHTML = `<div class="top"><h3>Pipeline</h3><button type="button" id="pipe-x" aria-label="Close" title="Close">&times;</button></div>
      <div class="row"><label>File <select id="pipe-file" aria-label="Index file"></select></label><button type="button" id="pipe-ref" aria-label="Refresh the list of files" title="Refresh the list of files">&#8635;</button>
        <button type="button" id="pipe-go" class="imp">Preview</button><span id="pipe-n" class="mut"></span></div>
      <div id="pipe-msg" class="mut" role="status"></div>
      ${admin() ? `<div class="row"><label>Engine <select id="pipe-engine" aria-label="Engine of the pipeline"><option value="finder">mzFinder</option><option value="untargeted">mzmine-like (Attributio)</option></select></label></div>` : ""}
      <div id="pipe-unt" hidden><div class="par">${UNT.map(([id, , , label, d]) => field("u-" + id, label, d, 'min="0"')).join("")}</div></div>
      <div id="pipe-fin" class="par">${form.main}</div>
      ${PF().nominalHtml(steps)}
      <details><summary>More</summary><div class="par">${form.more}</div></details>
      <div id="pipe-proof"></div><div class="charts" id="pipe-hist"><div class="ch a"></div><div class="ch b"></div></div><div class="charts" id="pipe-ex"></div><div id="pipe-run"></div>`;
    $("#pipe-x").onclick = () => dlg.close();
    if ($("#pipe-engine")) $("#pipe-engine").onchange = engineChanged;
    $("#pipe-go").onclick = preview; $("#pipe-ref").onclick = refresh;
    pform = /** @type {any} */ (window).PIPEFORM.mount(dlg, form.rs, { atDefault: id => (id === "floor" ? st.auto.floor : undefined), onReset });
    if ($("#pipe-nominal")) $("#pipe-nominal").onchange = () => nominalSwitch($("#pipe-nominal").checked);
    $("#pipe-floor").oninput = () => { st.auto.floor = false; $("#pipe-floor-why").textContent = "chosen"; };
    $("#pipe-ppm").oninput = () => { st.auto.ppm = true; };
    if (window.PIPER) window.PIPER.mount($("#pipe-run"), { q: s => dlg.querySelector(s), listIdx, onRefresh: fn => hooks.push(fn), gate: () => st.gate || { ok: true, table: true }, pool: getPool, recipe: () => recipe(values()), values, msg, chart, proofs: () => st.proofs, crate: () => st.crate, apply });
  }
  async function refresh() {
    st.files = await listIdx();
    hooks.forEach(fn => fn());
    $("#pipe-file").innerHTML = st.files.map(n => `<option>${esc(n)}</option>`).join("");
    if (!st.files.length) say("No .mzidx file: open an mzML in Data first, its index is made there.");
  }
  async function open() {
    if (!document.getElementById("pipe-css")) { const s = document.createElement("style"); s.id = "pipe-css"; s.textContent = CSS + (/** @type {any} */ (window).PIPEV ? /** @type {any} */ (window).PIPEV.CSS : "") + (/** @type {any} */ (window).PIPEQC ? /** @type {any} */ (window).PIPEQC.css : "") + (/** @type {any} */ (window).PIPEFORM ? /** @type {any} */ (window).PIPEFORM.css : "") + (/** @type {any} */ (window).PIPET ? /** @type {any} */ (window).PIPET.css : "") + (/** @type {any} */ (window).PIPEX ? /** @type {any} */ (window).PIPEX.css : ""); document.head.appendChild(s); }
    if (!dlg) build();
    if (!dlg.open) dlg.showModal();
    st.gate = gateState(readGate(window.QTOOLS.ctx.files), "");
    await refresh();
    try {
      await getPool();
      st.gate = gateState(readGate(window.QTOOLS.ctx.files), st.crate);
    } catch (e) { say(msg(e.key || "error.featFailed", e.params), true); }
  }

  window.PIPE = { open, state: st, gateState, recipe, values, DEF };
})();
