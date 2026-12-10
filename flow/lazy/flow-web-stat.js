// @ts-check
// Flow (administrator mode): table.stats, table.pca, table.kmd, table.compare and table.trend in this browser. The texts are `flow_stats`, `flow_pca`, `flow_kmd` of the `flowstat` .wasm, `flow_compare` of the `flowcompare` .wasm, `flow_trend` of the `flowtrend` .wasm and `flow_kinetic_class` of the `flowkinclass` .wasm (each loaded here only, when one of
// these steps runs): `mzlab_feat::flow_stat`, the functions `flow run` calls, so stat/1, the PCA answer, the Kendrick text and compare/1 are the same bytes (compare/1 names its table: the file name the native run reads, `tab.name`). The table is the alignment (or gap filling)
// of the same plan, kept in OPFS, or the table a `table.filter` view of it stands for (`F.liveJobs.tableOf`); `samples` and `design` are files of the plan (their text in S.samplesJson). The text is kept like the other results, under the key of the job. English only.
(() => {
  "use strict";
  const F = /** @type {any} */ (globalThis).FLOW;
  // step -> the .wasm function and the plan files it reads besides the table
  /** @type {Record<string, [string, string[]]>} */
  const OPS = { "table.stats": ["flow_stats", ["samples", "design"]], "table.pca": ["flow_pca", ["samples"]], "table.kmd": ["flow_kmd", []], "table.compare": ["flow_compare", ["samples"]], "table.kinetic_class": ["flow_kinetic_class", ["samples"]], "table.trend": ["flow_trend", ["samples", "levels"]] };
  // the plan files a step may leave unwired (an empty text goes to the .wasm)
  /** @type {Record<string, string[]>} */
  const OPTIONAL = { "table.compare": ["samples"], "table.kinetic_class": ["samples"], "table.trend": ["samples", "levels"] };
  const STEPS = Object.keys(OPS);
  /** the words of the warnings of the step on its card (`ev.note` of flow-live.js), none when it has none @param {any} x @param {any} inst @param {string[] | undefined} w */
  const note = (x, inst, w) => { if (w && w.length) x.notes.set(inst.id, w.map(k => F.message({ key: k, params: {} })).join(" ")); else x.notes.delete(inst.id); };
  const J = () => F.liveJobs, kit = () => F.runners.web.kit;
  const enc = (/** @type {string} */ s) => new TextEncoder().encode(s);
  const base = (/** @type {any} */ inst) => String(inst.step).split("@")[0];
  /** an error of a .wasm ({error_key, params} as text) as the page's {key, params} @param {any} e */
  const asError = e => { let j = null; try { j = JSON.parse(String(e)); } catch (_) { /* not JSON */ } return j && j.error_key ? Object.assign(new Error(j.error_key), { key: j.error_key, params: j.params || {} }) : e; };

  /** the text of a file of the plan on port `port` (null when the port is not wired, or the browser does not hold the file) @param {any} x @param {any} inst @param {string} port */
  const fileText = (x, inst, port) => {
    const ref = String(F.refs(inst, port)[0] || "");
    if (!ref.startsWith("file:")) return null;
    const t = x.S.samplesJson && x.S.samplesJson[ref.slice(5)];
    return typeof t === "string" ? t : null;
  };

  /** table.stats | table.pca | table.kmd | table.compare | table.kinetic_class | table.trend @param {any} x @param {any} spec @param {any} inst */
  const run = async (x, spec, inst) => {
    const [fn, ports] = OPS[base(inst)], j = J().job(spec), p = await kit().getPool();
    const optional = OPTIONAL[base(inst)] || [];
    // an optional port that is not wired is an empty text; a wired one the browser does not hold still waits for the computer
    // table.trend reads `levels` (annot/1) from the step of this plan that wrote it (F.webIdent.textOf)
    const texts = await Promise.all(ports.map(async port => (optional.includes(port) && !F.refs(inst, port).length ? "" : port === "levels" ? ((await F.webIdent.textOf(x, p, inst, port)) || { text: null }).text : fileText(x, inst, port))));
    const tab = await J().tableOf(x, p, inst, "table");
    if (!tab || texts.includes(null)) { await x.call("block", { job: j, by: "platform.computer" }); return {}; }
    const shas = await Promise.all(texts.map(t => J().sha(/** @type {string} */ (t))));
    const key = await J().sha([spec.key, ...shas, tab.key].join("\n")), hit = await J().recall(p, key);
    // table.kinetic_class with columns on also keeps the table with the class columns (OPFS, under the key of the job; the port `features`): a cached report without it runs again
    const cols = fn === "flow_kinetic_class" && ({ ...F.defaults(inst, F.stepOf(x.S.reg, inst), true), ...(inst.params || {}) }).columns === "on", tpath = J().DIR + key + ".features.mzfeat";
    const keepTable = () => x.files.set(inst.id + ".features", { id: inst.id, name: inst.id + ".features.mzfeat", key: key + ".features" });
    if (hit && (!cols || await J().has(p, tpath))) { if (cols) keepTable(); x.files.set(inst.id, { id: inst.id, name: hit.name, text: hit.text }); note(x, inst, hit.warnings); await F.webMsn.keep(hit.name, hit.text); await x.call("cached", { job: j }); return {}; }
    await x.call("started", { job: j });
    const t0 = performance.now(), params = JSON.stringify({ ...F.defaults(inst, F.stepOf(x.S.reg, inst), true), ...(inst.params || {}) });
    return J().detached(x, spec, inst, async () => {
      /** @type {Record<string, any>} */
      const m = { params };
      const own = fn === "flow_compare" || fn === "flow_kinetic_class" || fn === "flow_trend";
      if (own) m.name = tab.name;
      m.table = await tab.read();
      ports.forEach((port, i) => { m[port] = enc(/** @type {string} */ (texts[i])); });
      let text;
      try { text = await p.ident(fn === "flow_kinetic_class" ? "flowkinclass" : fn === "flow_trend" ? "flowtrend" : own ? "flowcompare" : "flowstat", fn, m); } catch (e) { throw asError(e); }
      if (cols) { await p.fs.write(tpath, (await p.ident("flowtab", "flow_table_with_kin", { table: m.table, kin: (await p.ident("flowkinclass", "flow_kinetic_block", m, true)).bytes }, true)).bytes.slice()); keepTable(); }
      const r = { name: inst.id + ".json", text };
      // a comparison that compared nothing ends ok with `warn.stats.nothingCompared` (`flow_stats_warnings`, the keys `flow run` records)
      const warnings = fn === "flow_stats" ? JSON.parse(await p.ident("flowstat", "flow_stats_warnings", { text })) : [];
      await F.webMsn.keep(r.name, r.text); await J().remember(p, key, { ...r, warnings }); note(x, inst, warnings);
      x.files.set(inst.id, { id: inst.id, ...r });
      await x.call("finished", { job: j, result: warnings.length ? { ms: performance.now() - t0, warnings } : { ms: performance.now() - t0 } });
    });
  };

  F.webStat = { run, STEPS };
})();
