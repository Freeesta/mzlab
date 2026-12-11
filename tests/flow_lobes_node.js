// The record of a run the page makes over the base chain (index, detection, alignment, gap filling): the meta of every feature job (`flow_job_meta` of the
// feature .wasm, from the lineage of `flow_job_lineage` of rotte, with the stored detections for the two table steps), spread whole into its report as
// flow-web-prov.js does, then `record_prov` of rotte (wasm-bindgen --target nodejs). Prints the prov/1 text.
// usage: node flow_lobes_node.js <feat pkg dir> <rotte pkg dir> <plan.json> <registry.json> <run folder of flow run> <name root>...
const fs = require("fs");
const path = require("path");
const crypto = require("crypto");
const feat = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const rotte = require(path.join(process.argv[3], "mzlab_rotte_wasm.js"));
const [plan, registry, out] = [fs.readFileSync(process.argv[4], "utf8"), fs.readFileSync(process.argv[5], "utf8"), process.argv[6]];
const roots = process.argv.slice(7);
const read = (name) => new Uint8Array(fs.readFileSync(path.join(out, name)));
const report = (instance, item, port, file, type, meta) => {
  const b = read(file);
  const r = { instance, item, outputs: [{ port, label: file, type, sha256: crypto.createHash("sha256").update(b).digest("hex"), bytes: b.length }], ms: 1 };
  return meta ? { ...r, ...JSON.parse(meta) } : r;
};
const meta = (inst, idx, stored) => {
  const reader = (k, off, len) => idx[k].subarray(off, off + len);
  return feat.flow_job_meta(rotte.flow_job_lineage(plan, registry, inst), reader, idx.map((x) => x.length), stored, 64);
};
const idx = roots.map((r) => read("idx-" + r + ".mzidx"));
const peaks = roots.map((r) => read("det-" + r + ".mzfeatf"));
const jobs = [];
roots.forEach((root, k) => {
  jobs.push(report("idx", root + ".mzML", "index", "idx-" + root + ".mzidx", "mzidx", null));
  jobs.push(report("det", root + ".mzML", "peaks", "det-" + root + ".mzfeatf", "peaks", meta("det", [idx[0], idx[k]], [])));
});
for (const inst of ["ali", "gap"]) jobs.push(report(inst, null, "table", inst + ".mzfeat", "table", meta(inst, [idx[0], idx[0], ...idx], peaks)));
process.stdout.write(rotte.flow_sched("record_prov", JSON.stringify({ plan, registry: JSON.parse(registry), jobs })));
