// The record of a run the page makes over two files whose detection estimates its own mass defect: for each file the meta of its detection (`flow_job_meta` of the
// feature .wasm, from the lineage of `flow_job_lineage` of rotte), then `record_prov` of rotte (what flow-web-prov.js does; wasm-bindgen --target nodejs). Prints the prov/1 text.
// usage: node flow_prov_estimates_node.js <feat pkg dir> <rotte pkg dir> <plan.json> <registry.json> <run folder of flow run> <name root>...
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
  if (meta) {
    const m = JSON.parse(meta);
    if (m.preset) r.preset = m.preset;
    r.estimates = m.estimates;
    r.mem = m.mem;
  }
  return r;
};
const lineage = rotte.flow_job_lineage(plan, registry, "det");
const first = read("idx-" + roots[0] + ".mzidx");
const jobs = [];
for (const root of roots) {
  const own = read("idx-" + root + ".mzidx");
  const idx = [first, own];
  const reader = (k, off, len) => idx[k].subarray(off, off + len);
  const meta = feat.flow_job_meta(lineage, reader, [first.length, own.length], [], 64);
  jobs.push(report("idx", root + ".mzML", "index", "idx-" + root + ".mzidx", "mzidx", null));
  jobs.push(report("det", root + ".mzML", "peaks", "det-" + root + ".mzfeatf", "peaks", meta));
}
process.stdout.write(rotte.flow_sched("record_prov", JSON.stringify({ plan, registry: JSON.parse(registry), jobs })));
