// @ts-check
// Flow (administrator mode): tp.suspects in this browser. The hypotheses of the tp.generate the step reads (`x.files`, the registry the plan made) go to `flow_suspects` of the `interp` .wasm
// (`mzlab_feat::flow_suspects::suspects_table`, the function `flow run` calls), so the `.mzfeat` is the same byte for byte. It is kept in OPFS under the key of the job, the way an alignment is,
// and `F.liveJobs.tableOf` hands it to features.union under the name `<id>.mzfeat` (the `origin` of the union). English only.
(() => {
  "use strict";
  const F = /** @type {any} */ (globalThis).FLOW;
  const STEPS = ["tp.suspects"];
  const J = () => F.liveJobs, kit = () => F.runners.web.kit;
  /** an error of a .wasm ({error_key, params} as text) as the page's {key, params} @param {any} e */
  const asError = e => { let j = null; try { j = JSON.parse(String(e)); } catch (_) { /* not JSON */ } return j && j.error_key ? Object.assign(new Error(j.error_key), { key: j.error_key, params: j.params || {} }) : e; };

  /** tp.suspects @param {any} x @param {any} spec @param {any} inst */
  const run = async (x, spec, inst) => {
    const j = J().job(spec), p = await kit().getPool(), gen = x.files.get(String(F.refs(inst, "hypotheses")[0] || "").split(".")[0]);
    if (!gen || !gen.text) { await x.call("block", { job: j, by: "platform.computer" }); return {}; }
    const key = await J().sha(spec.key + "\n" + await J().sha(gen.text)), path = J().DIR + key + ".mzfeat", keep = () => x.files.set(inst.id, { id: inst.id, name: inst.id + ".mzfeat", key });
    if (await J().has(p, path)) { keep(); await x.call("cached", { job: j }); return {}; }
    await x.call("started", { job: j });
    const t0 = performance.now(), params = JSON.stringify({ ...F.defaults(inst, F.stepOf(x.S.reg, inst), true), ...(inst.params || {}) });
    return J().detached(x, spec, inst, async () => {
      let table;
      try { table = (await p.ident("interp", "flow_suspects", { params, hypotheses: new TextEncoder().encode(gen.text) }, true)).bytes; } catch (e) { throw asError(e); }
      await p.fs.write(path, table.slice());
      keep();
      await x.call("finished", { job: j, result: { ms: performance.now() - t0 } });
    });
  };

  F.webTpTable = { run, STEPS };
})();
